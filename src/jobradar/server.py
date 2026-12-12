from __future__ import annotations

import os

from .api import create_app
from .data import load_postings, load_profile
from .index import JobIndex

_profile_path = os.environ.get("JOBRADAR_PROFILE")
app = create_app(
    JobIndex(load_postings(os.environ.get("JOBRADAR_POSTINGS", "data/sample_postings.json"))),
    load_profile(_profile_path) if _profile_path else None,
)
