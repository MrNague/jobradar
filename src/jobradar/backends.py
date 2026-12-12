from __future__ import annotations

from typing import Iterable

from .embedders import DEFAULT_MODEL, hashing_embedder, sentence_transformers_embedder
from .index import JobIndex
from .models import JobPosting
from .text import char_features
from .retrieval import DenseIndex, HybridIndex

BACKENDS = ("tfidf", "chars", "hash", "hybrid", "embeddings", "hybrid-embeddings")


def make_index(backend: str, postings: Iterable[JobPosting], model: str | None = None):
    """tfidf: word matching. chars: TF-IDF over character n-grams (sees inside word forms and
    compounds, offline). hash: hashed character n-grams as dense vectors. embeddings: a real
    model. hybrid fuses tfidf and chars; hybrid-embeddings fuses tfidf and the model."""
    items = list(postings)
    if backend == "tfidf":
        return JobIndex(items)
    if backend == "chars":
        return JobIndex(items, analyzer=char_features)
    if backend == "hash":
        return DenseIndex(items, hashing_embedder())
    if backend == "hybrid":
        return HybridIndex(JobIndex(items), JobIndex(items, analyzer=char_features))
    if backend in ("embeddings", "hybrid-embeddings"):
        name = model or DEFAULT_MODEL
        e5 = "e5" in name.lower()
        dense = DenseIndex(
            items,
            sentence_transformers_embedder(name),
            query_prefix="query: " if e5 else "",
            passage_prefix="passage: " if e5 else "",
        )
        return dense if backend == "embeddings" else HybridIndex(JobIndex(items), dense)
    raise ValueError(f"unknown backend: {backend} (choose from {', '.join(BACKENDS)})")
