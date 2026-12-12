"""Tailored application letters in German.

Without a language model the letter is assembled from the candidate's verified
facts, choosing the ones that match the posting. With one (any callable that
takes a prompt and returns text) the model writes the letter, but only from
the same facts. Nothing is invented either way.
"""
from __future__ import annotations

import re
from typing import Callable

from .analysis import Fit
from .drafts import ApplicationDraft
from .models import JobPosting, Profile


def _has_tag(lowered: str, tag: str) -> bool:
    """Word match that tolerates German endings (Sprachmodell, Sprachmodelle, Sprachmodellen)."""
    tail = "{0,3}" if len(tag) >= 5 else "{0}"
    pattern = rf"(?<![a-zäöüß0-9]){re.escape(tag)}[a-zäöüß]{tail}(?![a-zäöüß0-9])"
    return re.search(pattern, lowered) is not None


def pick_facts(posting: JobPosting, profile: Profile, limit: int = 4) -> list[str]:
    lowered = f"{posting.title}\n{posting.description}".lower()
    scored = []
    for order, fact in enumerate(profile.facts):
        hits = sum(1 for tag in fact.tags if tag != "*" and _has_tag(lowered, tag))
        generic = "*" in fact.tags
        scored.append((hits, generic, order, fact.text))
    chosen = sorted((s for s in scored if s[0] > 0), key=lambda s: (-s[0], s[2]))[:limit]
    if len(chosen) < 2:
        fillers = [s for s in scored if s[1] and s not in chosen]
        chosen += fillers[: 2 - len(chosen)]
    return [text for *_, text in sorted(chosen, key=lambda s: s[2])]


def _times(n: int) -> str:
    return "einmal" if n == 1 else f"{n}-mal"


def _logistics(posting: JobPosting, profile: Profile, fit: Fit) -> str:
    start = f"Ich kann {profile.start} mit bis zu {profile.availability_hours} Stunden pro Woche starten."
    if not fit.onsite_city:
        return start
    home = f"Ich wohne in {profile.home_city}" if profile.home_city else "Ich wohne nicht vor Ort"
    if profile.onsite_days_per_week > 0:
        presence = f"bin bereit, etwa {_times(profile.onsite_days_per_week)} pro Woche vor Ort in {fit.onsite_city} zu arbeiten"
        if fit.mobile_possible:
            return f"{start} {home} und {presence}; an den übrigen Tagen würde ich gern das angebotene mobile Arbeiten nutzen."
        return f"{start} {home} und {presence}. Ist darüber hinaus mobiles Arbeiten möglich?"
    return f"{start} {home}. Ist mobiles Arbeiten möglich?"


def build_prompt(posting: JobPosting, profile: Profile, fit: Fit, facts: list[str]) -> str:
    return (
        "Schreibe ein Bewerbungsanschreiben auf Deutsch (150 bis 220 Wörter, ohne Betreffzeile, "
        "ohne Adresskopf) für die Stelle unten.\n"
        "Regeln: Verwende ausschließlich die Fakten über den Bewerber. Erfinde nichts, auch keine "
        "Kenntnisse oder Erfahrungen. Greife konkrete Aufgaben der Anzeige auf. Beginne mit "
        "„Sehr geehrte Damen und Herren,“ und ende mit „Mit freundlichen Grüßen“ und dem Namen.\n\n"
        f"Stelle: {fit.headline} bei {posting.company}\n"
        f"Anzeigentext:\n{posting.description[:4000]}\n\n"
        f"Bewerber: {profile.name}\n{profile.studies}\n"
        "Fakten:\n" + "\n".join(f"- {f}" for f in facts) + "\n"
        f"Organisatorisches: {_logistics(posting, profile, fit)}\n"
        + (f"Sprachen: {profile.languages_line}\n" if profile.languages_line else "")
    )


def build_letter(
    posting: JobPosting,
    profile: Profile,
    fit: Fit,
    llm: Callable[[str], str] | None = None,
) -> ApplicationDraft:
    facts = pick_facts(posting, profile)
    subject = f"Bewerbung als {fit.headline}" if fit.headline else f"Bewerbung als {posting.title}"

    if llm is not None:
        body = llm(build_prompt(posting, profile, fit, facts)).strip()
        return ApplicationDraft(posting.id, subject, body + "\n")

    lowered = f"{posting.title}\n{posting.description}".lower()
    paragraphs = [
        "Sehr geehrte Damen und Herren,",
        f"mit großem Interesse habe ich Ihre Ausschreibung „{fit.headline}“ bei {posting.company} gelesen.",
        profile.studies,
    ]
    paragraphs += [" ".join(facts[i : i + 2]) for i in range(0, len(facts), 2)]
    if profile.languages_line and ("deutsch" in lowered or "englisch" in lowered):
        paragraphs.append(profile.languages_line)
    paragraphs += [
        _logistics(posting, profile, fit),
        "Über ein Gespräch freue ich mich sehr.",
        f"Mit freundlichen Grüßen\n{profile.name}",
    ]
    return ApplicationDraft(posting.id, subject, "\n\n".join(p for p in paragraphs if p.strip()) + "\n")


def build_email(posting: JobPosting, profile: Profile, fit: Fit) -> ApplicationDraft:
    """Short e-mail body for postings that are answered by e-mail, with CV and transcript attached."""
    facts = pick_facts(posting, profile, limit=2)
    subject = f"Bewerbung als {fit.headline}" if fit.headline else f"Bewerbung als {posting.title}"
    paragraphs = [
        "Sehr geehrte Damen und Herren,",
        f"hiermit bewerbe ich mich auf die Stelle „{fit.headline}“ bei {posting.company}.",
        profile.studies,
        " ".join(facts),
        "Meinen Lebenslauf und meine aktuelle Leistungsübersicht finden Sie im Anhang.",
        _logistics(posting, profile, fit),
        f"Mit freundlichen Grüßen\n{profile.name}",
    ]
    return ApplicationDraft(posting.id, subject, "\n\n".join(p for p in paragraphs if p.strip()) + "\n")
