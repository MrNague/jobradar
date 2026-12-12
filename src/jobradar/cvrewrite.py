"""Rebuild a CV so that an applicant-tracking system reads it well.

Nothing is invented. The text of each section (experience, projects, education,
languages) is copied from the user's CV; only the frame changes: standard
headings, a fixed order, contact data at the top, and a skills section that also
lists the skills the user confirmed for this posting. The user reads and edits
the result before it is used.
"""
from __future__ import annotations

import re
from dataclasses import dataclass, field

from .intake import find_skills

DISPLAY = {
    "pytorch": "PyTorch", "tensorflow": "TensorFlow", "scikit-learn": "scikit-learn", "mlflow": "MLflow",
    "fastapi": "FastAPI", "llm": "LLM", "rag": "RAG", "sql": "SQL", "aws": "AWS", "gcp": "GCP",
    "ci/cd": "CI/CD", "node.js": "Node.js", "postgresql": "PostgreSQL", "javascript": "JavaScript",
    "typescript": "TypeScript", "nlp": "NLP", "etl": "ETL", "numpy": "NumPy", "git": "Git",
    "github": "GitHub", "c++": "C++", "c#": "C#", "power bi": "Power BI", "hugging face": "Hugging Face",
}

SECTION_WORDS = {
    "skills": r"kenntnisse|fähigkeiten|skills|technologien|technologies|compétences|kompetenzen|technische",
    "experience": r"berufserfahrung|erfahrung|praxis|experience|expérience|werdegang|employment|tätigkeit",
    "projects": r"projekt|project|projet",
    "education": r"ausbildung|studium|schulbildung|bildung|education|formation|études|akademisch",
    "languages": r"sprachen|languages|langues|sprachkenntnisse",
    "summary": r"profil|summary|zusammenfassung|über mich|about me|résumé|kurzprofil",
}
ORDER = ("summary", "skills", "experience", "projects", "education", "languages", "other")
HEADINGS = {
    "de": {"summary": "Profil", "skills": "Kenntnisse", "experience": "Berufserfahrung", "projects": "Projekte",
           "education": "Ausbildung", "languages": "Sprachen", "other": "Weitere Angaben"},
    "en": {"summary": "Summary", "skills": "Skills", "experience": "Experience", "projects": "Projects",
           "education": "Education", "languages": "Languages", "other": "Additional"},
}
_EMAIL = re.compile(r"[\w.+-]+@[\w-]+\.[\w.-]+")
_PHONE = re.compile(r"(?:\+|00)?\d[\d /().-]{7,}\d")
_LINK = re.compile(r"(?:https?://|www\.)\S+|(?:github|linkedin)\.com/\S+", re.I)
_NAME_BAD = re.compile(
    r"(?i)lebenslauf|curriculum|\bcv\b|resume|bewerbung|kontakt|profil|summary|kenntnisse|skills|"
    r"erfahrung|ausbildung|studium|projekt|sprachen|seite|page"
)
_WORD = re.compile(r"^[A-ZÄÖÜÉÈ][a-zäöüßéèçA-ZÄÖÜ'-]+$")


@dataclass
class ParsedCv:
    header: list[str] = field(default_factory=list)
    sections: dict[str, list[str]] = field(default_factory=dict)


def detect_name(cv_text: str) -> str:
    """First line among the first ones that looks like a person's name, else ''."""
    seen = 0
    for raw in cv_text.splitlines():
        line = raw.strip()
        if not line:
            continue
        seen += 1
        if seen > 12:
            break
        parts = line.split()
        if (
            2 <= len(parts) <= 4
            and not any(ch.isdigit() for ch in line)
            and "@" not in line
            and not _NAME_BAD.search(line)
            and all(_WORD.match(p) for p in parts)
        ):
            return line
    return ""


def _heading_kind(line: str) -> str | None:
    stripped = re.sub(r"^[\s\d.)\-–•*#]+", "", line).strip().rstrip(":")
    if not stripped or len(stripped) > 50 or len(stripped.split()) > 6 or stripped.endswith((".", ",", ";")):
        return None
    lowered = stripped.lower()
    for kind, pattern in SECTION_WORDS.items():
        if re.search(pattern, lowered):
            return kind
    return None


def parse_cv(cv_text: str) -> ParsedCv:
    parsed = ParsedCv()
    current: str | None = None
    for raw in cv_text.splitlines():
        line = raw.rstrip()
        if not line.strip():
            if current:
                parsed.sections[current].append("")
            continue
        kind = _heading_kind(line)
        if kind:
            current = kind
            parsed.sections.setdefault(kind, [])
            continue
        if current is None:
            parsed.header.append(line.strip())
        else:
            parsed.sections[current].append(line.strip())
    return parsed


def shown(skill: str) -> str:
    return DISPLAY.get(skill, skill.title() if len(skill) > 3 else skill.upper())


def _is_contact(line: str, name: str = "") -> bool:
    text = line.strip()
    if not text:
        return False
    if name and text == name:
        return True
    rest = _EMAIL.sub("", text)
    rest = _LINK.sub("", rest)
    rest = _PHONE.sub("", rest).strip(" ,;|·-")
    return rest != text and len(rest) < 4


def _clean(lines: list[str], name: str = "") -> list[str]:
    out: list[str] = []
    for line in lines:
        if _is_contact(line, name):
            continue
        if line or (out and out[-1]):
            out.append(line)
    while out and not out[-1]:
        out.pop()
    return out


def contact_lines(parsed: ParsedCv, cv_text: str) -> list[str]:
    found: list[str] = []
    for pattern in (_EMAIL, _PHONE, _LINK):
        for match in pattern.finditer(cv_text):
            value = match.group(0).strip().rstrip(".,;")
            if value not in found:
                found.append(value)
    return found[:5]


def build_cv(
    cv_text: str,
    name: str,
    target_title: str,
    confirmed: list[str],
    lang: str = "de",
) -> str:
    """Return the new CV as plain text. `confirmed` = skills the user says they have."""
    parsed = parse_cv(cv_text)
    headings = HEADINGS["de" if lang == "de" else "en"]
    own = [s for s in find_skills(cv_text)]
    extra = [s for s in confirmed if s not in own]
    all_skills = list(dict.fromkeys(own + extra))

    blocks: list[str] = []
    top = [name] if name else []
    top += contact_lines(parsed, cv_text)
    leftover = [
        ln for ln in parsed.header
        if ln and ln != name and not _EMAIL.search(ln) and not _PHONE.fullmatch(ln.strip()) and not _LINK.search(ln)
    ]
    top += leftover[:3]
    if top:
        blocks.append("\n".join(top))

    summary = parsed.sections.get("summary")
    if summary and any(summary):
        summary_text = "\n".join(_clean(summary, name))
    elif all_skills:
        listed = ", ".join(shown(s) for s in all_skills[:5])
        if lang == "de":
            summary_text = f"Erfahrung in {listed}." + (f" Zielstelle: {target_title}." if target_title else "")
        else:
            summary_text = f"Experience in {listed}." + (f" Target role: {target_title}." if target_title else "")
    else:
        summary_text = ""
    if summary_text:
        blocks.append(headings["summary"] + "\n" + summary_text)

    skills_lines = _clean(parsed.sections.get("skills", []), name)
    if skills_lines:
        text = "\n".join(skills_lines)
        if extra:
            text += "\n" + ", ".join(shown(s) for s in extra)
    elif all_skills:
        text = ", ".join(shown(s) for s in all_skills)
    else:
        text = ""
    if text:
        blocks.append(headings["skills"] + "\n" + text)

    for kind in ("experience", "projects", "education", "languages"):
        lines = _clean(parsed.sections.get(kind, []), name)
        if lines:
            blocks.append(headings[kind] + "\n" + "\n".join(lines))
    other = _clean(parsed.sections.get("other", []), name)
    if other:
        blocks.append(headings["other"] + "\n" + "\n".join(other))
    return "\n\n".join(blocks).strip() + "\n"


def first_project_line(cv_text: str) -> str:
    lines = parse_cv(cv_text).sections.get("projects", [])
    for line in lines:
        cleaned = re.sub(r"^[\s•\-–*]+", "", line).strip()
        if len(cleaned) >= 25:
            return cleaned
    return ""


def is_german(text: str) -> bool:
    lowered = f" {text.lower()} "
    german = sum(lowered.count(w) for w in (" und ", " der ", " die ", " das ", " mit ", " für ", " wir ", " du ", "(m/w/d)", "ä", "ö", "ü"))
    english = sum(lowered.count(w) for w in (" and ", " the ", " with ", " for ", " we ", " you ", " our "))
    return german >= english
