"""Application drafts.

JobRadar never sends an application. It writes a draft to a file; the user
reads it, edits it and sends it from their own account.
"""
from __future__ import annotations

import re
from dataclasses import dataclass
from pathlib import Path

from .matching import MatchResult
from .models import JobPosting, Profile


@dataclass(frozen=True)
class ApplicationDraft:
    posting_id: str
    subject: str
    body: str


def build_draft(posting: JobPosting, profile: Profile, result: MatchResult) -> ApplicationDraft:
    skills = ", ".join(result.matched) if result.matched else "meine Programmierkenntnisse"
    body = (
        "[ENTWURF: bitte prüfen, anpassen und selbst absenden]\n\n"
        "Sehr geehrte Damen und Herren,\n\n"
        f"ich bewerbe mich auf Ihre Stelle „{posting.title}“ bei {posting.company}. "
        f"{profile.summary}\n\n"
        f"Zu Ihrer Ausschreibung passen insbesondere: {skills}.\n\n"
        f"Ich kann ab sofort mit bis zu {profile.availability_hours} Stunden pro Woche starten.\n\n"
        "Mit freundlichen Grüßen\n"
        f"{profile.name}\n"
    )
    return ApplicationDraft(posting.id, f"Bewerbung als {posting.title}", body)


def export_draft(draft: ApplicationDraft, directory: str | Path) -> Path:
    target = Path(directory)
    target.mkdir(parents=True, exist_ok=True)
    safe_id = re.sub(r"[^A-Za-z0-9_.-]", "_", draft.posting_id)
    path = target / f"{safe_id}.txt"
    path.write_text(f"Betreff: {draft.subject}\n\n{draft.body}", encoding="utf-8")
    return path
