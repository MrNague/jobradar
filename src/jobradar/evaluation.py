from __future__ import annotations

from typing import Any

from .index import JobIndex


def evaluate(index: JobIndex, cases: list[dict[str, Any]], k: int = 3) -> dict[str, float]:
    """Retrieval quality: hit@k and mean reciprocal rank over labelled queries.

    Each case is {"query": str, "relevant": [posting ids]}.
    """
    if not cases:
        raise ValueError("no evaluation cases")
    hits = 0
    reciprocal_sum = 0.0
    total = len(index.postings)
    for case in cases:
        relevant = set(case["relevant"])
        ranked = [h.posting_id for h in index.search(case["query"], k=total)]
        first = next((i for i, pid in enumerate(ranked, 1) if pid in relevant), None)
        if first is not None:
            reciprocal_sum += 1.0 / first
            if first <= k:
                hits += 1
    n = len(cases)
    return {"cases": float(n), "k": float(k), f"hit_at_{k}": hits / n, "mrr": reciprocal_sum / n}
