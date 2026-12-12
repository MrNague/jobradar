from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class JobPosting:
    id: str
    title: str
    company: str
    location: str
    description: str
    url: str = ""
    remote: bool = False
    hours_per_week: int | None = None


@dataclass(frozen=True)
class Fact:
    """One verified statement about the candidate, written as a German sentence.

    Letters only use these sentences. `tags` say when a fact is relevant: a fact
    is chosen when one of its tags appears in the posting.
    """

    text: str
    tags: tuple[str, ...] = ()


@dataclass(frozen=True)
class Profile:
    name: str
    summary: str
    skills: tuple[str, ...]
    availability_hours: int = 20
    remote_ok: bool = True
    locations: tuple[str, ...] = ()
    studies: str = ""
    languages_line: str = ""
    start: str = "ab sofort"
    home_city: str = ""
    onsite_days_per_week: int = 0
    facts: tuple[Fact, ...] = ()
