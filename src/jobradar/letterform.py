"""A cover letter built from fields the user fills in.

The program writes only the frame (greeting, structure, closing). Everything
that is a claim about the person comes from a field the user typed or checked.
A field left empty is reported in `missing`, never filled with an invented text.
"""
from __future__ import annotations

from .models import JobPosting, Profile

FIELDS = (
    ("sender", "Dein Name", "text", "Wie im Lebenslauf."),
    ("recipient", "Anrede", "text", "Zum Beispiel: Sehr geehrte Frau Müller, – oder: Sehr geehrte Damen und Herren,"),
    ("motivation", "Warum diese Stelle und dieses Unternehmen?", "area", "Zwei bis drei Sätze, die nur auf diese Firma passen."),
    ("proof", "Welches Projekt oder welche Erfahrung belegt deine Eignung?", "area", "Ein konkretes Projekt mit Werkzeugen und Ergebnis."),
    ("skills", "Passende Kenntnisse", "text", "Nur Dinge, die du wirklich kannst."),
    ("availability", "Verfügbarkeit", "text", "Stunden pro Woche und Starttermin."),
    ("extra", "Noch etwas? (optional)", "area", "Zum Beispiel Studienort, Umzug, Sprachen."),
)
REQUIRED = ("sender", "recipient", "motivation", "proof")


def default_fields(posting: JobPosting, profile: Profile, matched: tuple[str, ...]) -> dict[str, str]:
    skills = ", ".join(matched) if matched else ", ".join(profile.skills[:6])
    return {
        "sender": profile.name,
        "recipient": "Sehr geehrte Damen und Herren,",
        "motivation": "",
        "proof": "",
        "skills": skills,
        "availability": f"{profile.availability_hours} Stunden pro Woche, {profile.start}",
        "extra": "",
    }


def field_specs(values: dict[str, str]) -> list[dict]:
    return [
        {"key": key, "label": label, "kind": kind, "hint": hint,
         "required": key in REQUIRED, "value": values.get(key, "")}
        for key, label, kind, hint in FIELDS
    ]


def render_letter(posting: JobPosting, values: dict[str, str]) -> dict:
    get = lambda k: values.get(k, "").strip()  # noqa: E731
    missing = [label for key, label, _kind, _hint in FIELDS if key in REQUIRED and not get(key)]

    company = posting.company.strip()
    target = f"bei {company} " if company else ""
    paragraphs = [
        get("recipient") or "Sehr geehrte Damen und Herren,",
        f"mit großem Interesse habe ich Ihre Stellenanzeige „{posting.title.strip()}“ {target}gelesen und bewerbe mich hiermit.".replace("  ", " "),
    ]
    if get("motivation"):
        paragraphs.append(get("motivation"))
    proof = get("proof")
    skills = get("skills")
    if proof or skills:
        parts = []
        if skills:
            parts.append(f"Zu meinen Kenntnissen gehören {skills}.")
        if proof:
            parts.append(proof)
        paragraphs.append(" ".join(parts))
    if get("availability"):
        paragraphs.append(f"Ich stehe Ihnen mit {get('availability')} zur Verfügung.")
    if get("extra"):
        paragraphs.append(get("extra"))
    paragraphs.append("Über eine Einladung zu einem Gespräch freue ich mich.")
    paragraphs.append("Mit freundlichen Grüßen\n" + (get("sender") or "[Name]"))

    subject = f"Bewerbung als {posting.title.strip()}"
    return {"subject": subject, "body": "\n\n".join(paragraphs), "missing": missing}
