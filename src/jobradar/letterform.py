"""A cover letter built from fields the user fills in.

The program writes only the frame (greeting, structure, closing). Everything
that is a claim about the person comes from a field the user typed or checked.
A field left empty is reported in `missing`, never filled with an invented text.
"""
from __future__ import annotations

from .messages import tr
from .models import JobPosting, Profile

FIELDS = (
    ("sender", "text"),
    ("recipient", "text"),
    ("motivation", "area"),
    ("proof", "area"),
    ("skills", "text"),
    ("availability", "text"),
    ("extra", "area"),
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


def field_specs(values: dict[str, str], lang: str = "en") -> list[dict]:
    return [
        {"key": key, "label": tr(lang, "f_" + key), "kind": kind, "hint": tr(lang, "h_" + key),
         "required": key in REQUIRED, "value": values.get(key, "")}
        for key, kind in FIELDS
    ]


def render_letter(posting: JobPosting, values: dict[str, str], lang: str = "en") -> dict:
    get = lambda k: values.get(k, "").strip()  # noqa: E731
    missing = [tr(lang, "f_" + key) for key, _kind in FIELDS if key in REQUIRED and not get(key)]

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
