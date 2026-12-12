"""Turn what the user typed (CV text + free description) into a profile and search queries.

Everything here is a plain heuristic and is shown back to the user, who can see
which skills, place and hours were understood.
"""
from __future__ import annotations

import re
from dataclasses import dataclass

from .matching import TECH_VOCAB, _mentions
from .models import Profile

# Wider than the matching vocabulary: used to read CVs and to build search words.
SKILL_VOCAB = TECH_VOCAB + (
    "c++", "c#", "go", "kotlin", "swift", "php", "ruby", "matlab", "r", "scala",
    "excel", "power bi", "tableau", "langchain", "hugging face", "nlp",
    "computer vision", "machine learning", "deep learning", "data engineering",
    "etl", "mongodb", "redis", "graphql", "terraform", "jenkins", "opencv",
    "reinforcement learning", "statistik", "datenanalyse",
)

_AI_TERMS = {"llm", "rag", "embeddings", "langchain", "hugging face", "nlp", "machine learning",
             "deep learning", "pytorch", "tensorflow", "scikit-learn", "computer vision"}

_PLACE = re.compile(
    r"(?:\b(?:[Ii]n|bei|near|nahe|à|près de|aux alentours de|[Rr]egion)\s+)([A-ZÄÖÜ][\wäöüéèçß-]{2,}(?:[ -][A-ZÄÖÜ][\wäöüß-]+)?)"
)
_NOT_PLACES = {"Python", "Java", "Linux", "Docker", "Deutschland", "Germany", "Allemagne", "Remote",
               "Data", "Machine", "Kaiserslautern-Landau"}
_HOURS = re.compile(r"(?i)(\d{1,2})\s*(?:h\b|std|stunden|heures|hours|hrs)")
_REMOTE = re.compile(r"(?i)\bremote\b|home\s?office|télétravail|teletravail|mobiles?\s+arbeiten|à distance")
_ONSITE_ONLY = re.compile(r"(?i)uniquement sur place|nur vor ort|on-?site only|pas de remote|kein remote")
_GENERIC = {"git", "bash", "linux", "sql", "r", "go", "excel", "docker", "fastapi", "flask", "ci/cd", "numpy", "pandas"}
_INTERN = re.compile(r"(?i)praktikum|intern(?:ship)?\b|stage\b|stagiaire")
_JUNIOR = re.compile(r"(?i)berufseinsteiger|junior|vollzeit|full-?time|cdi|absolvent|graduate")


@dataclass(frozen=True)
class Intake:
    profile: Profile
    queries: tuple[str, ...]
    place: str
    understood: dict


def find_skills(text: str) -> tuple[str, ...]:
    lowered = text.lower()
    seen: list[str] = []
    for term in SKILL_VOCAB:
        if term not in seen and _mentions(lowered, term):
            seen.append(term)
    return tuple(seen)


def find_place(description: str) -> str:
    for match in _PLACE.finditer(description):
        place = match.group(1).strip()
        if place not in _NOT_PLACES and not place.lower() in SKILL_VOCAB:
            return place
    return ""


def find_hours(description: str) -> int | None:
    values = [int(m.group(1)) for m in _HOURS.finditer(description) if 3 <= int(m.group(1)) <= 40]
    return values[0] if values else None


def kind_of_job(description: str) -> str:
    if _INTERN.search(description):
        return "Praktikum"
    if _JUNIOR.search(description) and not re.search(r"(?i)werkstudent|working student|étudiant", description):
        return "Junior"
    return "Werkstudent"


def build_queries(description: str, skills: tuple[str, ...], limit: int = 3) -> tuple[str, ...]:
    kind = kind_of_job(description)
    # Skills named in the description come first: they say what the user wants now.
    wanted = [s for s in find_skills(description)] + [s for s in skills]
    topics: list[str] = []
    if any(s in _AI_TERMS for s in wanted):
        topics.append("KI")
    for skill in wanted:
        if skill in _GENERIC or skill in _AI_TERMS:
            continue  # too generic, or already covered by "KI"
        label = skill.title() if len(skill) > 3 else skill.upper()
        if label not in topics:
            topics.append(label)
    if len(topics) < 2:
        topics += [s.title() for s in wanted if s in ("python", "sql", "java")][:2]
    if not topics:
        topics = ["Informatik"]
    return tuple(f"{kind} {topic}" for topic in topics[:limit])


def build_intake(cv_text: str, description: str, name: str = "") -> Intake:
    cv_skills = find_skills(cv_text)
    wanted_skills = find_skills(description)
    skills = tuple(dict.fromkeys(cv_skills + wanted_skills))
    place = find_place(description)
    hours = find_hours(description) or 20
    remote_ok = not _ONSITE_ONLY.search(description)
    first_line = next((ln.strip() for ln in cv_text.splitlines() if ln.strip()), "")
    profile = Profile(
        name=name or (first_line if len(first_line) <= 40 else ""),
        summary=f"{description.strip()} {cv_text[:600]}".strip(),
        skills=skills,
        availability_hours=hours,
        remote_ok=remote_ok,
        locations=(place,) if place else (),
    )
    queries = build_queries(description, skills)
    understood = {
        "skills": list(skills),
        "place": place,
        "hours": hours,
        "remote_ok": remote_ok,
        "kind": kind_of_job(description),
    }
    return Intake(profile, queries, place, understood)
