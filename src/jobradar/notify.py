from __future__ import annotations

from datetime import date
from pathlib import Path
from typing import Sequence

from .analysis import Fit
from .liveness import Liveness
from .matching import MatchResult
from .models import JobPosting


def build_digest(
    entries: Sequence[tuple[JobPosting, MatchResult, "Liveness | None"]],
    today: str | None = None,
    fits: "dict[str, Fit] | None" = None,
) -> str:
    day = today or date.today().isoformat()
    lines = [f"# JobRadar digest ({day})", "", f"{len(entries)} matching postings.", ""]
    for posting, result, live in entries:
        lines.append(f"## {posting.title} ({posting.company})")
        lines.append(f"- score: {result.score:.2f}")
        fit = (fits or {}).get(posting.id)
        if fit is not None:
            lines.append(f"- fit: {fit.verdict} ({'; '.join(fit.reasons)})")
            if fit.master_required:
                lines.append("- warning: asks for a master's student")
            if fit.pay_hint:
                lines.append(f"- pay: {fit.pay_hint}")
        lines.append(f"- where: {'remote' if posting.remote else posting.location}")
        if posting.hours_per_week:
            lines.append(f"- hours per week: {posting.hours_per_week}")
        if result.matched:
            lines.append(f"- you have: {', '.join(result.matched)}")
        if result.gaps:
            lines.append(f"- missing: {', '.join(result.gaps)}")
        for note in result.notes:
            lines.append(f"- note: {note}")
        if live is not None:
            lines.append(f"- open: {live.status} ({live.reason})")
        if posting.url:
            lines.append(f"- link: {posting.url}")
        lines.append("")
    return "\n".join(lines)


def write_digest(text: str, path: str | Path) -> Path:
    target = Path(path)
    target.write_text(text, encoding="utf-8")
    return target
