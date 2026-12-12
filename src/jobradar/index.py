from __future__ import annotations

import math
from collections import Counter
from dataclasses import dataclass
from typing import Callable, Iterable

from .chunking import chunk_text
from .models import JobPosting
from .text import features


@dataclass(frozen=True)
class Chunk:
    posting_id: str
    position: int
    text: str


@dataclass(frozen=True)
class Hit:
    posting_id: str
    score: float
    text: str


def build_chunks(
    items: list[JobPosting], max_chars: int = 500, overlap: int = 80
) -> tuple[list[Chunk], list[str]]:
    """Chunks of every posting, plus the text to index for each (title, company, place + passage)."""
    chunks: list[Chunk] = []
    texts: list[str] = []
    for p in items:
        header = f"{p.title} {p.company} {p.location}"
        parts = chunk_text(p.description, max_chars, overlap) or [p.title]
        for position, part in enumerate(parts):
            chunks.append(Chunk(p.id, position, part))
            texts.append(f"{header} {part}")
    return chunks, texts


def _cosine(a: dict[str, float], b: dict[str, float]) -> float:
    if len(a) > len(b):
        a, b = b, a
    return sum(v * b.get(t, 0.0) for t, v in a.items())


class JobIndex:
    """TF-IDF index over chunks of job descriptions (pure Python, no dependencies).

    The retrieval backend is deliberately small. Replacing `_vectorize` with an
    embedding model keeps the rest of the pipeline unchanged.
    """

    def __init__(
        self,
        postings: Iterable[JobPosting],
        max_chars: int = 500,
        overlap: int = 80,
        analyzer: Callable[[str], list[str]] = features,
    ):
        items = list(postings)
        self.postings: dict[str, JobPosting] = {p.id: p for p in items}
        if len(self.postings) != len(items):
            raise ValueError("duplicate posting ids")

        self.chunks, texts = build_chunks(items, max_chars, overlap)
        self._analyze = analyzer
        docs = [analyzer(text) for text in texts]
        if not self.chunks:
            raise ValueError("nothing to index")

        n = len(docs)
        df: Counter[str] = Counter()
        for doc in docs:
            df.update(set(doc))
        self._idf = {t: math.log((1 + n) / (1 + c)) + 1.0 for t, c in df.items()}
        self._vectors = [self._vectorize(doc) for doc in docs]

    def _vectorize(self, tokens: list[str]) -> dict[str, float]:
        counts = Counter(t for t in tokens if t in self._idf)
        vec = {t: (1.0 + math.log(c)) * self._idf[t] for t, c in counts.items()}
        norm = math.sqrt(sum(v * v for v in vec.values()))
        return {t: v / norm for t, v in vec.items()} if norm else {}

    def scores(self, query: str) -> dict[str, float]:
        """Best chunk similarity per posting for a query."""
        q = self._vectorize(self._analyze(query))
        best: dict[str, float] = {}
        if not q:
            return best
        for chunk, vec in zip(self.chunks, self._vectors):
            s = _cosine(q, vec)
            if s > best.get(chunk.posting_id, 0.0):
                best[chunk.posting_id] = s
        return best

    def search(self, query: str, k: int = 5) -> list[Hit]:
        q = self._vectorize(self._analyze(query))
        if not q:
            return []
        best: dict[str, Hit] = {}
        for chunk, vec in zip(self.chunks, self._vectors):
            s = _cosine(q, vec)
            if s > 0.0 and (chunk.posting_id not in best or s > best[chunk.posting_id].score):
                best[chunk.posting_id] = Hit(chunk.posting_id, s, chunk.text)
        ranked = sorted(best.values(), key=lambda h: (-h.score, h.posting_id))
        return ranked[: max(k, 0)]
