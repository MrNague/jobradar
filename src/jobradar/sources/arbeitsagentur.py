"""Search adapter for the Jobsuche service of the Bundesagentur für Arbeit.

Search lives at /pc/v6/jobs (the older /pc/v4/jobs search now answers 403).
A search result only carries title, employer, place and reference number; the
full description comes from /pc/v4/jobdetails/{base64(reference number)}.
Both response shapes found in the public documentation are parsed, because
the service has changed before. If the service changes again, `jobradar fetch`
fails with a clear message and `parse_response` is the one place to adjust.
"""
from __future__ import annotations

import base64
import json
import time
import urllib.error
import urllib.request
from dataclasses import replace
from typing import Any, Callable
from urllib.parse import urlencode

from ..models import JobPosting

BASE_URL = "https://rest.arbeitsagentur.de/jobboerse/jobsuche-service/pc"
SEARCH_URL = f"{BASE_URL}/v6/jobs"
DETAIL_URL = f"{BASE_URL}/v4/jobdetails/{{token}}"
PUBLIC_URL = "https://www.arbeitsagentur.de/jobsuche/jobdetail/{refnr}"
API_KEY = "jobboerse-jobsuche"

FetchJson = Callable[[str], dict[str, Any]]


def build_query_url(
    was: str,
    wo: str | None = None,
    umkreis: int = 50,
    size: int = 25,
    page: int = 1,
    since: int | None = 28,
    field: str | None = None,
) -> str:
    params: dict[str, Any] = {"was": was, "umkreis": umkreis, "size": size, "page": page}
    if field:
        params["berufsfeld"] = field
    if wo:
        params["wo"] = wo
    if since is not None:
        params["veroeffentlichtseit"] = since
    return f"{SEARCH_URL}?{urlencode(params)}"


def _place(item: dict[str, Any]) -> str:
    locations = item.get("stellenlokationen") or []
    if locations:
        address = (locations[0] or {}).get("adresse") or {}
        if address.get("ort"):
            return address["ort"]
    return (item.get("arbeitsort") or {}).get("ort", "")


def parse_response(data: dict[str, Any]) -> list[JobPosting]:
    """Parse a search response (v6 'ergebnisliste' or the older 'stellenangebote')."""
    items = data.get("ergebnisliste")
    if items is None:
        items = data.get("stellenangebote")
    postings: list[JobPosting] = []
    for item in items or []:
        refnr = item.get("referenznummer") or item.get("refnr")
        title = item.get("stellenangebotsTitel") or item.get("titel") or item.get("beruf")
        if not refnr or not title:
            continue
        profession = item.get("beruf") or ""
        postings.append(
            JobPosting(
                id=f"ba-{refnr}",
                title=title,
                company=item.get("firma") or item.get("arbeitgeber") or "",
                location=_place(item),
                description=f"{title}. {profession}".strip(),
                url=PUBLIC_URL.format(refnr=refnr),
                remote=bool(item.get("homeofficemoeglich")),
            )
        )
    return postings


def detail_url(refnr: str) -> str:
    token = base64.b64encode(refnr.encode("utf-8")).decode("ascii")
    return DETAIL_URL.format(token=token)


def fetch_description(refnr: str, fetch_json: FetchJson) -> str:
    data = fetch_json(detail_url(refnr))
    return data.get("stellenangebotsBeschreibung") or data.get("stellenbeschreibung") or ""


def _default_fetch_json(url: str) -> dict[str, Any]:
    request = urllib.request.Request(
        url,
        headers={
            "X-API-Key": API_KEY,
            "Accept": "application/json",
            "User-Agent": "jobradar/0.1 (personal job search tool)",
        },
    )
    with urllib.request.urlopen(request, timeout=15) as response:
        return json.loads(response.read().decode("utf-8"))


def search(
    was: str,
    wo: str | None = None,
    umkreis: int = 50,
    size: int = 25,
    since: int | None = 28,
    details: bool = False,
    field: str | None = None,
    fetch_json: FetchJson = _default_fetch_json,
    sleep: Callable[[float], None] = time.sleep,
) -> list[JobPosting]:
    """Search listings. With details=True, load each full description.

    A posting whose detail page answers 404 or 410 is gone and is dropped, so
    the result only contains postings that are still online.
    """
    postings = parse_response(fetch_json(build_query_url(was, wo, umkreis, size, 1, since, field)))
    if not details:
        return postings

    kept: list[JobPosting] = []
    for posting in postings:
        refnr = posting.id.removeprefix("ba-")
        try:
            text = fetch_description(refnr, fetch_json)
        except urllib.error.HTTPError as err:
            if err.code in (404, 410):
                continue
            raise
        kept.append(replace(posting, description=text or posting.description))
        sleep(0.3)
    return kept
