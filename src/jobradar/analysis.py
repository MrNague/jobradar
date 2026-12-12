"""Read a posting the way a person does: is it technical, where is the job, what is required."""
from __future__ import annotations

import re
from dataclasses import dataclass

from .matching import _mentions, tech_terms
from .models import JobPosting

TECH_STEMS = (
    "software", "entwickl", "programmier", "machine learning", "künstliche intelligenz",
    "llm", "sprachmodell", "informatik", "data science", "datenanalyse", "algorithm",
)
NON_TECH_STEMS = (
    "buchhaltung", "accounting", "controlling", "marketing", "social media", "social-media",
    "podcast", "videoproduktion", "journalis", "redaktion", "wirtschaftswissenschaft", "bwl",
    "vertrieb", "recruiting", "pflege", "forschungsmanagement", "whitepaper", "veranstaltung",
    "rechnungsstellung", "steuerbüro",
)

_SITE = re.compile(
    r"(?:Geschäftsstelle|Standort|Büro|Niederlassung)\s+in\s+([A-ZÄÖÜ][\wäöüß-]+)"
)
_MOBILE = re.compile(r"(?i)mobiles?\s+arbeiten|home\s?office|remote|hybrid|telearbeit")
_HOURS = re.compile(r"(?i)maximal\s+(\d{1,2})\s+stunden|(\d{1,2})\s*[-–]\s*(\d{1,2})\s+stunden")
_MASTER = re.compile(
    r"(?is)(?:studier\w*|studium|student\w*)[^.\n]{0,80}\bim\s+master\b|\bmaster(?:studium|-studium)\b"
)
_GERMAN = re.compile(
    r"(?is)deutsch\w*[^.\n]{0,40}(?:c1|c2|verhandlungssicher|sehr gut)|(?:c1|c2)[^.\n]{0,20}deutsch"
)
_PAY = re.compile(r"(?i)(Entgeltgruppe\s*\d+[^\n.]*|\d+[,.]?\d*\s*(?:€|Euro)\s*(?:/|pro)\s*Stunde)")
_HEADLINE = re.compile(r"Werkstudent(?:in)?\s+(?:im Bereich|für|im|in)\s+[^\n(]{2,50}\(m/w/d\)")


@dataclass(frozen=True)
class Fit:
    verdict: str  # "good" | "maybe" | "poor"
    reasons: tuple[str, ...]
    headline: str
    onsite_city: str
    mobile_possible: bool
    hours_max: int | None
    master_required: bool
    german_required: bool
    pay_hint: str


def analyze(posting: JobPosting) -> Fit:
    text = f"{posting.title}\n{posting.description}"
    lowered = text.lower()

    tech_markers = [t for t in TECH_STEMS if t in lowered]
    if _mentions(lowered, "ki"):
        tech_markers.append("ki")
    tech_score = len(tech_markers) + len(tech_terms(text))
    non_tech = [t for t in NON_TECH_STEMS if t in lowered]

    reasons: list[str] = []
    if len(non_tech) >= 2 and len(non_tech) >= tech_score:
        verdict = "poor"
        reasons.append("tasks do not look technical: " + ", ".join(non_tech[:4]))
    elif non_tech or tech_score < 3:
        verdict = "maybe"
        reasons.append("mixed or weak technical content")
    else:
        verdict = "good"
        reasons.append("technical content: " + ", ".join(tech_markers[:4] or list(tech_terms(text))[:4]))

    site = _SITE.search(text)
    onsite_city = site.group(1) if site else ""
    mobile = bool(_MOBILE.search(text))
    if onsite_city:
        reasons.append(f"work is based in {onsite_city}" + (", mobile work mentioned" if mobile else ""))

    hours = None
    hm = _HOURS.search(text)
    if hm:
        hours = int(hm.group(1) or hm.group(3))

    master = bool(_MASTER.search(text))
    if master:
        reasons.append("asks for a master's student")
    german = bool(_GERMAN.search(text))
    pay = _PAY.search(text)
    head = _HEADLINE.search(text)

    return Fit(
        verdict=verdict,
        reasons=tuple(reasons),
        headline=head.group(0) if head else posting.title,
        onsite_city=onsite_city,
        mobile_possible=mobile,
        hours_max=hours,
        master_required=master,
        german_required=german,
        pay_hint=pay.group(1).strip() if pay else "",
    )
