from __future__ import annotations

import json
from dataclasses import asdict
from pathlib import Path
from typing import Any

from .models import Fact, JobPosting, Profile


def load_postings(path: str | Path) -> list[JobPosting]:
    raw = json.loads(Path(path).read_text(encoding="utf-8"))
    return [
        JobPosting(
            id=d["id"],
            title=d["title"],
            company=d.get("company", ""),
            location=d.get("location", ""),
            description=d.get("description", ""),
            url=d.get("url", ""),
            remote=bool(d.get("remote", False)),
            hours_per_week=d.get("hours_per_week"),
        )
        for d in raw
    ]


def save_postings(postings: list[JobPosting], path: str | Path) -> None:
    Path(path).write_text(
        json.dumps([asdict(p) for p in postings], ensure_ascii=False, indent=2), encoding="utf-8"
    )


def load_profile(path: str | Path) -> Profile:
    d = json.loads(Path(path).read_text(encoding="utf-8"))
    return Profile(
        name=d["name"],
        summary=d.get("summary", ""),
        skills=tuple(d.get("skills", [])),
        availability_hours=int(d.get("availability_hours", 20)),
        remote_ok=bool(d.get("remote_ok", True)),
        locations=tuple(d.get("locations", [])),
        studies=d.get("studies", ""),
        languages_line=d.get("languages_line", ""),
        start=d.get("start", "ab sofort"),
        home_city=d.get("home_city", ""),
        onsite_days_per_week=int(d.get("onsite_days_per_week", 0)),
        facts=tuple(
            Fact(text=f["text"], tags=tuple(t.lower() for t in f.get("tags", [])))
            for f in d.get("facts", [])
        ),
    )


def load_cases(path: str | Path) -> list[dict[str, Any]]:
    return json.loads(Path(path).read_text(encoding="utf-8"))
