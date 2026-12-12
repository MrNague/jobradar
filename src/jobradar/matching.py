from __future__ import annotations

import re
from dataclasses import dataclass

from .index import JobIndex
from .models import JobPosting, Profile

TECH_VOCAB = (
    "python", "pytorch", "tensorflow", "scikit-learn", "pandas", "numpy", "mlflow",
    "fastapi", "flask", "django", "docker", "kubernetes", "aws", "azure", "gcp",
    "sql", "postgresql", "spark", "airflow", "snowflake", "java", "spring",
    "typescript", "javascript", "react", "node.js", "rust", "bash", "linux", "git",
    "slurm", "rag", "llm", "embeddings", "ci/cd",
)


@dataclass(frozen=True)
class MatchResult:
    posting_id: str
    score: float
    matched: tuple[str, ...]
    gaps: tuple[str, ...]
    notes: tuple[str, ...]


def _mentions(lowered: str, term: str) -> bool:
    return re.search(rf"(?<![a-z0-9]){re.escape(term)}(?![a-z0-9])", lowered) is not None


def tech_terms(text: str) -> tuple[str, ...]:
    lowered = text.lower()
    return tuple(t for t in TECH_VOCAB if _mentions(lowered, t))


def score_posting(posting: JobPosting, profile: Profile, similarity: float = 0.0) -> MatchResult:
    mentioned = tech_terms(f"{posting.title} {posting.description}")
    have = {s.lower() for s in profile.skills}
    matched = tuple(t for t in mentioned if t in have)
    gaps = tuple(t for t in mentioned if t not in have)

    coverage = len(matched) / len(mentioned) if mentioned else 0.5
    score = 0.6 * coverage + 0.4 * min(1.0, similarity * 3.0)

    notes: list[str] = []
    if posting.hours_per_week and posting.hours_per_week > profile.availability_hours:
        score *= 0.5
        notes.append(f"needs {posting.hours_per_week} h/week, you offer {profile.availability_hours}")
    if posting.remote:
        if not profile.remote_ok:
            score *= 0.5
            notes.append("remote, but you prefer on-site")
    elif profile.locations and not any(
        loc.lower() in posting.location.lower() for loc in profile.locations
    ):
        score *= 0.4
        notes.append(f"on-site in {posting.location}")

    return MatchResult(posting.id, round(score, 3), matched, gaps, tuple(notes))


def rank(index: JobIndex, profile: Profile, min_score: float = 0.0) -> list[MatchResult]:
    query = f"{profile.summary} {' '.join(profile.skills)}"
    sims = index.scores(query)
    results = [
        score_posting(p, profile, sims.get(pid, 0.0)) for pid, p in index.postings.items()
    ]
    results = [r for r in results if r.score >= min_score]
    return sorted(results, key=lambda r: (-r.score, r.posting_id))
