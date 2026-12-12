"""Dense and hybrid retrievers with the same interface as JobIndex."""
from __future__ import annotations

import math
from typing import Iterable

from .embedders import Embedder
from .index import Hit, build_chunks
from .models import JobPosting


def _normalize(vec: list[float]) -> list[float]:
    norm = math.sqrt(sum(v * v for v in vec))
    return [v / norm for v in vec] if norm else vec


def _dot(a: list[float], b: list[float]) -> float:
    return sum(x * y for x, y in zip(a, b))


class DenseIndex:
    """Passages as vectors; a query finds the passages whose vectors point the same way."""

    def __init__(
        self,
        postings: Iterable[JobPosting],
        embed: Embedder,
        max_chars: int = 500,
        overlap: int = 80,
        query_prefix: str = "",
        passage_prefix: str = "",
    ):
        items = list(postings)
        self.postings = {p.id: p for p in items}
        if len(self.postings) != len(items):
            raise ValueError("duplicate posting ids")
        self.chunks, texts = build_chunks(items, max_chars, overlap)
        if not self.chunks:
            raise ValueError("nothing to index")
        self._embed = embed
        self._query_prefix = query_prefix
        self._vectors = [_normalize(v) for v in embed([passage_prefix + t for t in texts])]

    def _best_per_posting(self, query: str) -> dict[str, Hit]:
        q = _normalize(self._embed([self._query_prefix + query])[0])
        best: dict[str, Hit] = {}
        for chunk, vec in zip(self.chunks, self._vectors):
            score = _dot(q, vec)
            if chunk.posting_id not in best or score > best[chunk.posting_id].score:
                best[chunk.posting_id] = Hit(chunk.posting_id, score, chunk.text)
        return best

    def scores(self, query: str) -> dict[str, float]:
        return {pid: hit.score for pid, hit in self._best_per_posting(query).items()}

    def search(self, query: str, k: int = 5) -> list[Hit]:
        if not query.strip():
            return []
        ranked = sorted(self._best_per_posting(query).values(), key=lambda h: (-h.score, h.posting_id))
        return ranked[: max(k, 0)]


class HybridIndex:
    """Reciprocal rank fusion of several retrievers: a posting ranked high by any of them rises."""

    def __init__(self, *indexes, rrf_k: int = 60):
        if not indexes:
            raise ValueError("need at least one index")
        self.indexes = indexes
        self.postings = indexes[0].postings
        self.chunks = indexes[0].chunks
        self._rrf_k = rrf_k

    def scores(self, query: str) -> dict[str, float]:
        return self.indexes[0].scores(query)

    def search(self, query: str, k: int = 5) -> list[Hit]:
        total = len(self.postings)
        fused: dict[str, float] = {}
        text: dict[str, str] = {}
        for index in self.indexes:
            for rank, hit in enumerate(index.search(query, total), start=1):
                fused[hit.posting_id] = fused.get(hit.posting_id, 0.0) + 1.0 / (self._rrf_k + rank)
                text.setdefault(hit.posting_id, hit.text)
        ranked = sorted(fused.items(), key=lambda item: (-item[1], item[0]))
        return [Hit(pid, score, text[pid]) for pid, score in ranked[: max(k, 0)]]
