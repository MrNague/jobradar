from __future__ import annotations

import urllib.error
import urllib.request
from dataclasses import dataclass
from typing import Callable
from urllib.parse import urlparse

CLOSED_MARKERS = (
    "no longer available",
    "no longer accepting",
    "has been removed",
    "job is archived",
    "archived or the deadline has passed",
    "nicht mehr verfügbar",
    "bereits vergeben",
    "abgelaufen",
    "stelle wurde besetzt",
)

Fetch = Callable[[str], "tuple[int, str]"]


@dataclass(frozen=True)
class Liveness:
    status: str  # "open" | "closed" | "unknown"
    reason: str


def default_fetch(url: str, timeout: float = 10.0) -> tuple[int, str]:
    request = urllib.request.Request(
        url, headers={"User-Agent": "jobradar/0.1 (personal job search tool)"}
    )
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            body = response.read(300_000).decode("utf-8", errors="replace")
            return response.status, body
    except urllib.error.HTTPError as err:
        return err.code, ""


def check_posting_url(url: str, fetch: Fetch = default_fetch) -> Liveness:
    """Decide whether a posting page is still open.

    Aggregators often show 'updated minutes ago' for pages that the employer
    has archived. The only reliable signal is the page itself: its HTTP status
    and the notices it shows. Anything unclear is reported as 'unknown', never
    as 'open'.
    """
    parsed = urlparse(url)
    if parsed.scheme not in ("http", "https") or not parsed.netloc:
        return Liveness("unknown", "not an http(s) url")
    try:
        status, body = fetch(url)
    except (OSError, ValueError) as err:
        return Liveness("unknown", f"request failed: {err}")

    if status in (404, 410):
        return Liveness("closed", f"http {status}")
    if status >= 400:
        return Liveness("unknown", f"http {status}")

    lowered = body.lower()
    for marker in CLOSED_MARKERS:
        if marker in lowered:
            return Liveness("closed", f"page says: {marker}")
    return Liveness("open", f"http {status}")
