"""The operations a user interface needs, without any web framework.

The web API (`api.py`) and any other front end call this class. Sending is two
steps: `preview` returns the exact e-mail and an id that is tied to its content;
`send` accepts only that id. So what was shown is what is sent, and nothing is
sent without a preview first. The id is a random token, not a hash of the content:
a web page that knows (or guesses) the content still cannot compute it.
"""
from __future__ import annotations

import json
import secrets
import smtplib
from dataclasses import dataclass
from pathlib import Path
from typing import Callable, Sequence

from .analysis import Fit, analyze
from .apply import (
    EMAIL_RE,
    SmtpSettings,
    build_message,
    find_emails,
    preview as render_preview,
    send_application,
    smtp_settings_from_env,
)
from .drafts import ApplicationDraft
from .index import JobIndex
from .letters import build_email, build_letter
from .matching import MatchResult, rank
from .models import JobPosting, Profile


class ServiceError(Exception):
    """code is one of: not_found, invalid, conflict, unavailable."""

    def __init__(self, code: str, message: str):
        super().__init__(message)
        self.code = code
        self.message = message


@dataclass(frozen=True)
class _Pending:
    draft: ApplicationDraft
    to: str
    attachments: tuple[Path, ...]


def _fit_dict(fit: Fit) -> dict:
    return {
        "verdict": fit.verdict,
        "reasons": list(fit.reasons),
        "headline": fit.headline,
        "onsite_city": fit.onsite_city,
        "mobile_possible": fit.mobile_possible,
        "hours_max": fit.hours_max,
        "master_required": fit.master_required,
        "german_required": fit.german_required,
        "pay_hint": fit.pay_hint,
    }


class JobRadarService:
    def __init__(
        self,
        index: JobIndex,
        profile: Profile,
        attachment_dir: str | Path | None = None,
        log_path: str | Path = "applications.log",
        settings_loader: Callable[[], SmtpSettings] = smtp_settings_from_env,
        smtp_factory: Callable[..., smtplib.SMTP] = smtplib.SMTP,
        llm: Callable[[str], str] | None = None,
    ):
        self.index = index
        self.profile = profile
        self._attachment_dir = Path(attachment_dir) if attachment_dir else None
        self._log = Path(log_path)
        self._settings_loader = settings_loader
        self._smtp_factory = smtp_factory
        self._llm = llm
        self._pending: dict[str, _Pending] = {}

    # ---- reading -------------------------------------------------------

    def _posting(self, posting_id: str) -> JobPosting:
        try:
            return self.index.postings[posting_id]
        except KeyError:
            raise ServiceError("not_found", f"no posting with id {posting_id}") from None

    def _applied(self, posting_id: str) -> bool:
        if not self._log.exists():
            return False
        lines = self._log.read_text(encoding="utf-8").splitlines()
        return any(json.loads(line).get("id") == posting_id for line in lines if line.strip())

    def _row(self, posting: JobPosting, result: MatchResult, fit: Fit) -> dict:
        return {
            "id": posting.id,
            "title": fit.headline,
            "company": posting.company,
            "location": posting.location,
            "remote": posting.remote,
            "url": posting.url,
            "score": result.score,
            "matched": list(result.matched),
            "gaps": list(result.gaps),
            "notes": list(result.notes),
            "fit": _fit_dict(fit),
            "applied": self._applied(posting.id),
        }

    def list_postings(self, min_score: float = 0.0, include_poor: bool = False) -> list[dict]:
        rows = []
        for result in rank(self.index, self.profile, min_score):
            posting = self.index.postings[result.posting_id]
            fit = analyze(posting)
            if fit.verdict == "poor" and not include_poor:
                continue
            rows.append(self._row(posting, result, fit))
        return rows

    def get_posting(self, posting_id: str) -> dict:
        posting = self._posting(posting_id)
        fit = analyze(posting)
        result = next(r for r in rank(self.index, self.profile) if r.posting_id == posting_id)
        row = self._row(posting, result, fit)
        row["description"] = posting.description
        row["emails"] = find_emails(posting.description)
        return row

    def search(self, query: str, k: int = 5) -> list[dict]:
        out = []
        for hit in self.index.search(query, k):
            posting = self.index.postings[hit.posting_id]
            out.append(
                {
                    "id": posting.id,
                    "title": posting.title,
                    "company": posting.company,
                    "location": posting.location,
                    "score": round(hit.score, 3),
                    "passage": hit.text,
                }
            )
        return out

    def attachments(self) -> list[str]:
        if self._attachment_dir is None or not self._attachment_dir.is_dir():
            return []
        return sorted(p.name for p in self._attachment_dir.iterdir() if p.is_file())

    # ---- writing -------------------------------------------------------

    def make_letter(self, posting_id: str, style: str = "email") -> dict:
        posting = self._posting(posting_id)
        fit = analyze(posting)
        if style == "email":
            draft = build_email(posting, self.profile, fit)
        elif style == "letter":
            draft = build_letter(posting, self.profile, fit, self._llm)
        else:
            raise ServiceError("invalid", "style must be 'email' or 'letter'")
        return {"subject": draft.subject, "body": draft.body}

    def _resolve_attachments(self, names: Sequence[str]) -> tuple[Path, ...]:
        paths = []
        for name in names:
            safe = Path(name).name
            if self._attachment_dir is None or safe != name or safe not in self.attachments():
                raise ServiceError("invalid", f"unknown attachment: {name}")
            paths.append(self._attachment_dir / safe)
        return tuple(paths)

    # ---- sending: preview first, then send ------------------------------

    def preview(
        self, posting_id: str, to: str, subject: str, body: str, attachments: Sequence[str] = ()
    ) -> dict:
        posting = self._posting(posting_id)
        to = to.strip()
        if not EMAIL_RE.fullmatch(to):
            raise ServiceError("invalid", f"not an e-mail address: {to}")
        if not subject.strip() or not body.strip():
            raise ServiceError("invalid", "subject and text must not be empty")
        paths = self._resolve_attachments(attachments)
        draft = ApplicationDraft(
            posting.id, subject.strip(), body.rstrip() + "\n"
        )

        try:
            sender = self._settings_loader().sender
            configured = True
        except ValueError:
            sender, configured = "(sender not configured)", False

        message = build_message(draft, to, sender, paths)
        key = secrets.token_hex(10)
        self._pending[key] = _Pending(draft, to, paths)

        applied = self._applied(posting.id)
        warnings = []
        if applied:
            warnings.append("You already applied to this posting.")
        if analyze(posting).master_required:
            warnings.append("The posting asks for a master's student.")
        if not configured:
            warnings.append("Sending is not set up: the SMTP environment variables are missing.")
        return {
            "preview_id": key,
            "preview": render_preview(message),
            "warnings": warnings,
            "can_send": configured and not applied,
        }

    def send(self, preview_id: str) -> dict:
        pending = self._pending.get(preview_id)
        if pending is None:
            raise ServiceError("not_found", "unknown or expired preview: preview the e-mail again")
        if self._applied(pending.draft.posting_id):
            raise ServiceError("conflict", "you already applied to this posting")
        try:
            settings = self._settings_loader()
        except ValueError as err:
            raise ServiceError("unavailable", str(err)) from None
        try:
            send_application(
                pending.draft, pending.to, pending.attachments, settings, lambda _text: True, self._smtp_factory
            )
        except (OSError, smtplib.SMTPException) as err:
            raise ServiceError("unavailable", f"sending failed: {err}") from None
        with self._log.open("a", encoding="utf-8") as handle:
            handle.write(
                json.dumps({"id": pending.draft.posting_id, "to": pending.to, "subject": pending.draft.subject}) + "\n"
            )
        del self._pending[preview_id]
        return {"status": "sent", "to": pending.to}
