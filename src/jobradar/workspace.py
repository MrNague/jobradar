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
from .cvrewrite import build_cv, detect_name, first_project_line, is_german, shown
from .intake import Intake, build_intake, find_skills
from .letterform import default_fields, field_specs, render_letter
from .matching import rank, score_posting
from .messages import tr
from .models import JobPosting
from .service import ServiceError
from .sources import arbeitsagentur

# queries, place -> postings; may raise OSError when the network is down
PostingSource = Callable[[Sequence[str], str], list[JobPosting]]

MAX_SESSIONS = 20
MAX_CV_CHARS = 30_000
MAX_POSTING_CHARS = 30_000
MATCH_THRESHOLD = 90  # apply only from this keyword match on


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
    new_cv: dict[str, str] = field(default_factory=dict)
    have: dict[str, list[str]] = field(default_factory=dict)


class Workspace:
    def __init__(self, source: PostingSource, fallback: Sequence[JobPosting] = ()):
        self._source = source
        self._fallback = list(fallback)
        self._sessions: dict[str, Session] = {}

    # ---- helpers ------------------------------------------------------

    def _session(self, sid: str, lang: str = "en") -> Session:
        try:
            return self._sessions[sid]
        except KeyError:
            raise ServiceError("not_found", tr(lang, "s_unknown_session")) from None

    def _posting(self, session: Session, pid: str, lang: str = "en") -> JobPosting:
        for posting in session.postings:
            if posting.id == pid:
                if pid in session.pasted:
                    return replace(posting, description=session.pasted[pid])
                return posting
        raise ServiceError("not_found", tr(lang, "s_no_posting", pid=pid))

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

    def create(self, cv_text: str, description: str, lang: str = "en") -> dict:
        cv_text, description = cv_text.strip(), description.strip()
        if len(cv_text) < 30:
            raise ServiceError("invalid", tr(lang, "s_cv_short"))
        if len(description) < 10:
            raise ServiceError("invalid", tr(lang, "s_desc_short"))
        if len(cv_text) > MAX_CV_CHARS or len(description) > MAX_CV_CHARS:
            raise ServiceError("invalid", tr(lang, "s_too_long"))

        intake = build_intake(cv_text, description)
        source, notice = "live", ""
        try:
            postings = self._source(intake.queries, intake.place)
        except (OSError, ValueError) as err:
            postings = []
            source = "fallback"
            notice = tr(lang, "n_offline", err=err)
        if not postings and source == "live":
            notice = tr(lang, "n_none")
        if source == "fallback":
            postings = list(self._fallback)
        index = JobIndex(postings) if postings else None

        if len(self._sessions) >= MAX_SESSIONS:
            self._sessions.pop(next(iter(self._sessions)))
        session = Session(secrets.token_hex(8), cv_text, description, intake, postings, source, notice, index=index)
        self._sessions[session.id] = session
        return self._summary(session)

    def overview(self, sid: str, lang: str = "en") -> dict:
        session = self._session(sid, lang)
        out = self._summary(session)
        out["postings"] = [
            {"id": p.id, "title": p.title, "company": p.company, "location": p.location,
             "remote": p.remote, "url": p.url}
            for p in session.postings
        ]
        return out

    def ranking(self, sid: str, include_poor: bool = False, lang: str = "en") -> dict:
        session = self._session(sid, lang)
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

    def posting(self, sid: str, pid: str, lang: str = "en") -> dict:
        session = self._session(sid, lang)
        posting = self._posting(session, pid, lang)
        fit = analyze(posting)
        return {
            "id": posting.id, "title": posting.title, "company": posting.company,
            "location": posting.location, "url": posting.url, "remote": posting.remote,
            "description": posting.description, "has_text": pid in session.pasted,
            "verdict": fit.verdict, "reasons": list(fit.reasons),
        }

    def paste_text(self, sid: str, pid: str, text: str, lang: str = "en") -> dict:
        session = self._session(sid, lang)
        self._posting(session, pid, lang)  # must exist
        text = text.strip()
        if len(text) < 80:
            raise ServiceError("invalid", tr(lang, "s_paste_short"))
        if len(text) > MAX_POSTING_CHARS:
            raise ServiceError("invalid", tr(lang, "s_too_long"))
        session.pasted[pid] = text
        return {"status": "saved", "chars": len(text)}

    def ats(self, sid: str, pid: str, lang: str = "en") -> dict:
        session = self._session(sid, lang)
        if pid not in session.pasted:
            raise ServiceError("invalid", tr(lang, "s_paste_first"))
        posting = self._posting(session, pid, lang)
        report = ats_report(session.cv_text, f"{posting.title}\n{posting.description}", session.intake.profile, lang)
        report["posting"] = {"id": posting.id, "title": posting.title, "company": posting.company}
        return report

    # ---- rewrite the CV for one posting ---------------------------------

    def _posting_text(self, session: Session, pid: str, lang: str) -> tuple[JobPosting, str]:
        if pid not in session.pasted:
            raise ServiceError("invalid", tr(lang, "s_paste_first"))
        posting = self._posting(session, pid, lang)
        return posting, f"{posting.title}\n{posting.description}"

    def _match(self, session: Session, cv_text: str, posting_text: str, lang: str) -> dict:
        report = ats_report(cv_text, posting_text, session.intake.profile, lang)
        return {"percent": report["score"], "ready": report["score"] >= MATCH_THRESHOLD,
                "threshold": MATCH_THRESHOLD, "missing": report["missing_tech"]}

    def rewrite_questions(self, sid: str, pid: str, lang: str = "en") -> dict:
        session = self._session(sid, lang)
        posting, text = self._posting_text(session, pid, lang)
        report = ats_report(session.cv_text, text, session.intake.profile, lang)
        name = session.intake.profile.name or detect_name(session.cv_text)
        return {
            "posting": {"id": posting.id, "title": posting.title, "company": posting.company},
            "name": name,
            "match_before": report["score"],
            "threshold": MATCH_THRESHOLD,
            "ask": list(report["gaps"]),          # the user must say whether he has them
            "auto": list(report["add_to_cv"]),    # he declared them already: they only go into the CV
            "have": list(session.have.get(pid, [])),
        }

    def rewrite(self, sid: str, pid: str, have: Sequence[str], name: str = "", lang: str = "en") -> dict:
        session = self._session(sid, lang)
        posting, text = self._posting_text(session, pid, lang)
        report = ats_report(session.cv_text, text, session.intake.profile, lang)
        allowed = set(report["gaps"]) | set(report["add_to_cv"])
        accepted = [h.strip().lower() for h in have if h.strip().lower() in allowed]  # nothing else can enter the CV
        confirmed = list(dict.fromkeys(list(report["add_to_cv"]) + accepted))
        name = name.strip()[:80] or session.intake.profile.name or detect_name(session.cv_text)
        if name != session.intake.profile.name:
            session.intake = replace(session.intake, profile=replace(session.intake.profile, name=name))
            session.letters.pop(pid, None)
        draft = build_cv(session.cv_text, name, posting.title, confirmed, "de" if is_german(text) else "en")
        session.new_cv[pid] = draft
        session.have[pid] = accepted
        after = self._match(session, draft, text, lang)
        skipped = [g for g in report["gaps"] if g not in accepted]
        return {"draft": draft, "match_before": report["score"], "match_after": after["percent"],
                "ready": after["ready"], "threshold": MATCH_THRESHOLD,
                "added": [shown(s) for s in confirmed], "skipped": [shown(s) for s in skipped]}

    def confirm_cv(self, sid: str, pid: str, text: str, lang: str = "en") -> dict:
        session = self._session(sid, lang)
        posting, posting_text = self._posting_text(session, pid, lang)
        text = text.strip()
        if len(text) < 150:
            raise ServiceError("invalid", tr(lang, "s_cv_confirm_short"))
        if len(text) > MAX_CV_CHARS:
            raise ServiceError("invalid", tr(lang, "s_too_long"))
        session.new_cv[pid] = text + "\n"
        session.letters.pop(pid, None)  # the letter is drafted again from the verified CV
        return self._match(session, text, posting_text, lang)

    def letter_form(self, sid: str, pid: str, lang: str = "en") -> dict:
        session = self._session(sid, lang)
        posting = self._posting(session, pid, lang)
        values = session.letters.get(pid)
        match = None
        cv = session.new_cv.get(pid)
        if cv and pid in session.pasted:
            match = self._match(session, cv, f"{posting.title}\n{posting.description}", lang)
        if values is None:
            if cv:
                wanted = set(find_skills(f"{posting.title}\n{posting.description}"))
                matched = tuple(s for s in find_skills(cv) if s in wanted)
            else:
                matched = score_posting(posting, session.intake.profile).matched
            values = default_fields(posting, session.intake.profile, matched)
            if cv:
                values.update(_drafted(posting, matched, cv))
        out = {"posting": {"id": posting.id, "title": posting.title, "company": posting.company},
               "fields": field_specs(values, lang), "match": match}
        return out

    def letter(self, sid: str, pid: str, values: dict[str, str], lang: str = "en") -> dict:
        session = self._session(sid, lang)
        posting = self._posting(session, pid, lang)
        clean = {k: str(v)[:4000] for k, v in values.items()}
        session.letters[pid] = clean
        out = render_letter(posting, clean, lang)
        out["posting"] = {"id": posting.id, "title": posting.title, "company": posting.company}
        out["fields"] = field_specs(clean, lang)
        return out


def _drafted(posting: JobPosting, matched: Sequence[str], cv_text: str) -> dict[str, str]:
    """German motivation and proof, built only from the posting and the verified CV."""
    out: dict[str, str] = {}
    company = posting.company.strip()
    listed = ", ".join(shown(s) for s in list(matched)[:4])
    where = f"bei {company}" if company else "in Ihrem Team"
    if listed:
        out["motivation"] = (f"Besonders reizt mich die Stelle {where}, weil ich dort meine Kenntnisse in {listed} "
                             "praktisch einsetzen und weiter vertiefen kann.")
    else:
        out["motivation"] = f"Besonders reizt mich die Stelle {where}, weil ich dort praktische Erfahrung sammeln und mich einbringen kann."
    project = first_project_line(cv_text)
    if project:
        out["proof"] = f"Ein Beispiel aus meiner Praxis: {project.rstrip('.')}."
    return out
