"""One job search session: CV + description -> postings -> ranking -> ATS -> letter.

A session lives in memory only. Closing the program forgets the CV text.
Nothing here sends anything: sending stays in `service.py` (preview, then confirm).
"""
from __future__ import annotations

import secrets
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field, replace
from typing import Callable, Sequence

from .analysis import analyze
from .ats import ats_report
from .index import JobIndex
from .intake import Intake, build_intake
from .letterform import default_fields, field_specs, render_letter
from .matching import rank, score_posting
from .models import JobPosting
from .service import ServiceError
from .sources import arbeitsagentur

# queries, place -> postings; may raise OSError when the network is down
PostingSource = Callable[[Sequence[str], str], list[JobPosting]]

MAX_SESSIONS = 20
MAX_CV_CHARS = 30_000
MAX_POSTING_CHARS = 30_000


def live_source(per_query: int = 15, workers: int = 6, fetch_json=None) -> PostingSource:
    """Search the Bundesagentur für Arbeit and load full descriptions in parallel."""

    def run(queries: Sequence[str], place: str) -> list[JobPosting]:
        kwargs = {"fetch_json": fetch_json} if fetch_json else {}
        found: dict[str, JobPosting] = {}
        for query in queries:
            batch = arbeitsagentur.search(query, wo=place or None, size=per_query, **kwargs)
            for posting in batch:
                found.setdefault(posting.id, posting)

        def detail(posting: JobPosting) -> JobPosting | None:
            fetch = fetch_json or arbeitsagentur._default_fetch_json
            try:
                text = arbeitsagentur.fetch_description(posting.id.removeprefix("ba-"), fetch)
            except OSError:  # includes HTTPError: 404/410 = gone, other errors = skip it
                return None
            return replace(posting, description=text or posting.description)

        with ThreadPoolExecutor(max_workers=workers) as pool:
            return [p for p in pool.map(detail, list(found.values())) if p is not None]

    return run


@dataclass
class Session:
    id: str
    cv_text: str
    description: str
    intake: Intake
    postings: list[JobPosting]
    source: str  # "live" | "fallback"
    notice: str = ""
    pasted: dict[str, str] = field(default_factory=dict)
    letters: dict[str, dict[str, str]] = field(default_factory=dict)
    index: JobIndex | None = None


class Workspace:
    def __init__(self, source: PostingSource, fallback: Sequence[JobPosting] = ()):
        self._source = source
        self._fallback = list(fallback)
        self._sessions: dict[str, Session] = {}

    # ---- helpers ------------------------------------------------------

    def _session(self, sid: str) -> Session:
        try:
            return self._sessions[sid]
        except KeyError:
            raise ServiceError("not_found", "unknown session: start again from the first page") from None

    def _posting(self, session: Session, pid: str) -> JobPosting:
        for posting in session.postings:
            if posting.id == pid:
                if pid in session.pasted:
                    return replace(posting, description=session.pasted[pid])
                return posting
        raise ServiceError("not_found", f"no posting with id {pid} in this session")

    def _summary(self, session: Session) -> dict:
        return {
            "id": session.id,
            "source": session.source,
            "notice": session.notice,
            "count": len(session.postings),
            "queries": list(session.intake.queries),
            "understood": session.intake.understood,
        }

    # ---- steps --------------------------------------------------------

    def create(self, cv_text: str, description: str) -> dict:
        cv_text, description = cv_text.strip(), description.strip()
        if len(cv_text) < 30:
            raise ServiceError("invalid", "the CV text is empty or too short: upload your CV or paste its text")
        if len(description) < 10:
            raise ServiceError("invalid", "describe what you are looking for in a few words")
        if len(cv_text) > MAX_CV_CHARS or len(description) > MAX_CV_CHARS:
            raise ServiceError("invalid", "text too long")

        intake = build_intake(cv_text, description)
        source, notice = "live", ""
        try:
            postings = self._source(intake.queries, intake.place)
        except (OSError, ValueError) as err:
            postings = []
            source = "fallback"
            notice = f"The live job search is not reachable ({err}). Showing the local example postings instead."
        if not postings and source == "live":
            notice = "The search found no posting for these words. Try describing the role differently."
        if source == "fallback":
            postings = list(self._fallback)
        index = JobIndex(postings) if postings else None

        if len(self._sessions) >= MAX_SESSIONS:
            self._sessions.pop(next(iter(self._sessions)))
        session = Session(secrets.token_hex(8), cv_text, description, intake, postings, source, notice, index=index)
        self._sessions[session.id] = session
        return self._summary(session)

    def overview(self, sid: str) -> dict:
        session = self._session(sid)
        out = self._summary(session)
        out["postings"] = [
            {"id": p.id, "title": p.title, "company": p.company, "location": p.location,
             "remote": p.remote, "url": p.url}
            for p in session.postings
        ]
        return out

    def ranking(self, sid: str, include_poor: bool = False) -> dict:
        session = self._session(sid)
        rows = []
        if session.index is not None:
            for result in rank(session.index, session.intake.profile):
                posting = session.index.postings[result.posting_id]
                fit = analyze(posting)
                if fit.verdict == "poor" and not include_poor:
                    continue
                rows.append({
                    "id": posting.id,
                    "title": posting.title,
                    "company": posting.company,
                    "location": posting.location,
                    "remote": posting.remote,
                    "url": posting.url,
                    "percent": round(result.score * 100),
                    "matched": list(result.matched),
                    "gaps": list(result.gaps),
                    "notes": list(result.notes),
                    "verdict": fit.verdict,
                    "reasons": list(fit.reasons),
                    "has_text": posting.id in session.pasted,
                })
        out = self._summary(session)
        out["rows"] = rows
        out["hidden"] = len(session.postings) - len(rows)
        return out

    def posting(self, sid: str, pid: str) -> dict:
        session = self._session(sid)
        posting = self._posting(session, pid)
        fit = analyze(posting)
        return {
            "id": posting.id, "title": posting.title, "company": posting.company,
            "location": posting.location, "url": posting.url, "remote": posting.remote,
            "description": posting.description, "has_text": pid in session.pasted,
            "verdict": fit.verdict, "reasons": list(fit.reasons),
        }

    def paste_text(self, sid: str, pid: str, text: str) -> dict:
        session = self._session(sid)
        self._posting(session, pid)  # must exist
        text = text.strip()
        if len(text) < 80:
            raise ServiceError("invalid", "paste the whole description of the posting (it looks too short)")
        if len(text) > MAX_POSTING_CHARS:
            raise ServiceError("invalid", "text too long")
        session.pasted[pid] = text
        return {"status": "saved", "chars": len(text)}

    def ats(self, sid: str, pid: str) -> dict:
        session = self._session(sid)
        if pid not in session.pasted:
            raise ServiceError("invalid", "paste the description of the posting first")
        posting = self._posting(session, pid)
        report = ats_report(session.cv_text, f"{posting.title}\n{posting.description}", session.intake.profile)
        report["posting"] = {"id": posting.id, "title": posting.title, "company": posting.company}
        return report

    def letter_form(self, sid: str, pid: str) -> dict:
        session = self._session(sid)
        posting = self._posting(session, pid)
        values = session.letters.get(pid)
        if values is None:
            matched = score_posting(posting, session.intake.profile).matched
            values = default_fields(posting, session.intake.profile, matched)
        return {"posting": {"id": posting.id, "title": posting.title, "company": posting.company},
                "fields": field_specs(values)}

    def letter(self, sid: str, pid: str, values: dict[str, str]) -> dict:
        session = self._session(sid)
        posting = self._posting(session, pid)
        clean = {k: str(v)[:4000] for k, v in values.items()}
        session.letters[pid] = clean
        out = render_letter(posting, clean)
        out["posting"] = {"id": posting.id, "title": posting.title, "company": posting.company}
        out["fields"] = field_specs(clean)
        return out
