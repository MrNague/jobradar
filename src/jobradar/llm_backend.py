"""Optional language-model backend for letters. Needs ANTHROPIC_API_KEY."""
from __future__ import annotations

import json
import os
import urllib.request
from typing import Any, Callable

API_URL = "https://api.anthropic.com/v1/messages"
DEFAULT_MODEL = "claude-sonnet-5-5"


def _post(payload: dict[str, Any], api_key: str) -> dict[str, Any]:
    request = urllib.request.Request(
        API_URL,
        data=json.dumps(payload).encode("utf-8"),
        headers={
            "x-api-key": api_key,
            "anthropic-version": "2023-06-01",
            "content-type": "application/json",
        },
    )
    with urllib.request.urlopen(request, timeout=60) as response:
        return json.loads(response.read().decode("utf-8"))


def anthropic_llm(
    api_key: str | None = None,
    model: str | None = None,
    post: Callable[[dict[str, Any], str], dict[str, Any]] = _post,
) -> Callable[[str], str]:
    key = api_key or os.environ.get("ANTHROPIC_API_KEY")
    if not key:
        raise ValueError("set ANTHROPIC_API_KEY to use --llm anthropic")
    chosen = model or os.environ.get("JOBRADAR_MODEL", DEFAULT_MODEL)

    def call(prompt: str) -> str:
        data = post(
            {"model": chosen, "max_tokens": 1024, "messages": [{"role": "user", "content": prompt}]},
            key,
        )
        return "".join(b.get("text", "") for b in data.get("content", []) if b.get("type") == "text")

    return call
