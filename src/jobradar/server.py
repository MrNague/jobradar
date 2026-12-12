from __future__ import annotations

import os

from .api import create_app
from .data import load_postings, load_profile
from .index import JobIndex
from .workspace import Workspace, live_source

_profile_path = os.environ.get("JOBRADAR_PROFILE")
_postings = load_postings(os.environ.get("JOBRADAR_POSTINGS", "data/sample_postings.json"))
app = create_app(
    JobIndex(_postings),
    load_profile(_profile_path) if _profile_path else None,
    workspace=Workspace(live_source(), fallback=_postings),
)
