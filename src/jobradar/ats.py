"""Compare a CV with one posting the way an applicant-tracking system does.

An ATS mostly looks for the words of the posting in the CV. This module lists
which important words of the posting the CV already contains and which it does
not, and checks a few basics (sections, contact data, length). It never invents
anything: a missing word is only suggested for the CV if the user said they have
that skill; otherwise it is reported as a gap.
"""
from __future__ import annotations

import re
from collections import Counter

from .intake import SKILL_VOCAB
from .matching import _mentions
from .models import Profile
from .text import tokenize

_SECTIONS = {
    "experience": r"erfahrung|berufserfahrung|praxis|experience|expérience|werdegang|employment",
    "education": r"ausbildung|studium|bildung|education|formation|études",
    "skills": r"kenntnisse|skills|fähigkeiten|compétences|technologien|technologies",
    "projects": r"projekt|project|projet",
    "languages": r"sprachen|languages|langues",
}
_EMAIL = re.compile(r"[\w.+-]+@[\w-]+\.[\w.-]+")
_PHONE = re.compile(r"(?:\+|00)?\d[\d /().-]{7,}\d")
_FILLER = frozenset(
    """
    sowie werden wurde bitte stelle unser unsere unserem unseren ihre ihren ihrer ihnen ihrem
    über unter bereich bereichen aufgaben profil wir bieten suchen gesucht mitarbeiter team
    kenntnisse erfahrung erfahrungen idealerweise gute guter gutes sehr viel viele mehr
    your will with from have this that they their about work working job position role
    also more year years must should well able including within across
    """.split()
)


def _terms_of_posting(text: str) -> tuple[list[str], list[str]]:
    """(technical terms, other frequent words) found in the posting."""
    lowered = text.lower()
    tech = [t for t in dict.fromkeys(SKILL_VOCAB) if _mentions(lowered, t)]
    counts = Counter(w for w in tokenize(text) if len(w) >= 5 and w not in _FILLER and not w.isdigit())
    tech_words = {w for t in tech for w in t.split()}
    other = [w for w, c in counts.most_common(40) if c >= 2 and w not in tech_words][:10]
    return tech, other


def _sections(cv: str) -> dict[str, bool]:
    lowered = cv.lower()
    return {name: re.search(pattern, lowered) is not None for name, pattern in _SECTIONS.items()}


def ats_report(cv_text: str, posting_text: str, profile: Profile) -> dict:
    cv_lower = cv_text.lower()
    tech, other = _terms_of_posting(posting_text)

    found_tech = [t for t in tech if _mentions(cv_lower, t)]
    missing_tech = [t for t in tech if t not in found_tech]
    found_other = [w for w in other if w in cv_lower]
    missing_other = [w for w in other if w not in found_other]

    declared = {s.lower() for s in profile.skills}
    add_to_cv = [t for t in missing_tech if t in declared]  # the user says they have it
    real_gaps = [t for t in missing_tech if t not in declared]

    weight_total = 2 * len(tech) + len(other)
    weight_found = 2 * len(found_tech) + len(found_other)
    score = round(100 * weight_found / weight_total) if weight_total else 0

    sections = _sections(cv_text)
    checks = []
    for name, present in sections.items():
        if name in ("projects", "languages"):
            continue
        checks.append({"label": f"Section: {name}", "ok": present,
                       "tip": "" if present else f"Add a clearly titled '{name}' section; an ATS reads titles to sort your data."})
    has_email = bool(_EMAIL.search(cv_text))
    has_phone = bool(_PHONE.search(cv_text))
    checks.append({"label": "E-mail address", "ok": has_email, "tip": "" if has_email else "Write your e-mail address as plain text at the top."})
    checks.append({"label": "Phone number", "ok": has_phone, "tip": "" if has_phone else "Add a phone number as plain text."})
    words = len(cv_text.split())
    ok_length = 150 <= words <= 900
    checks.append({"label": f"Length ({words} words)", "ok": ok_length,
                   "tip": "" if ok_length else ("Very short: add concrete projects and tools." if words < 150 else "Long: keep one page, cut the oldest or least relevant lines.")})
    checks.append({"label": "Plain text readable", "ok": words > 30,
                   "tip": "" if words > 30 else "Almost no text was read: avoid images, text boxes and scanned PDFs."})

    tips = []
    if add_to_cv:
        tips.append("You told us you know " + ", ".join(add_to_cv) + ", and the posting asks for it, but your CV does not say it. Write it in your skills section and in one project line.")
    if real_gaps:
        tips.append("Not on your CV and not in your profile: " + ", ".join(real_gaps) + ". Only add these if they are true; otherwise mention you are learning them.")
    if missing_other:
        tips.append("Words the posting repeats that your CV lacks: " + ", ".join(missing_other[:6]) + ". Use them where they describe real work.")
    tips.append("Use the same spelling as the posting (for example 'Machine Learning', not 'ML' only): an ATS matches words.")
    tips.append("Save as a text-based PDF, one column, standard headings, no tables or icons for skills.")

    verified = [t for t in found_tech]
    summary = ""
    if verified:
        summary = (
            "Mit praktischer Erfahrung in " + ", ".join(verified[:5]) + " bewerbe ich mich auf die Stelle \u201e"
            + (posting_title(posting_text) or "Werkstudent") + "\u201c."
        )
    return {
        "score": score,
        "found": found_tech + found_other,
        "missing_tech": missing_tech,
        "add_to_cv": add_to_cv,
        "gaps": real_gaps,
        "missing_other": missing_other,
        "checks": checks,
        "tips": tips,
        "summary_suggestion": summary,
    }


def posting_title(text: str) -> str:
    first = text.strip().splitlines()[0] if text.strip() else ""
    return first[:80]
