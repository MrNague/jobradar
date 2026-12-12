"""Text to vector functions. An embedder maps a list of texts to a list of vectors."""
from __future__ import annotations

import re
import zlib
from typing import Callable

Embedder = Callable[[list[str]], list[list[float]]]
DEFAULT_MODEL = "intfloat/multilingual-e5-small"


def hashing_embedder(dim: int = 1024, ngrams: tuple[int, int] = (3, 5)) -> Embedder:
    """Dependency-free embedder over character n-grams.

    It does not understand meaning, but it sees inside German compound words and
    inflections ("Bilderkennung" and "Bildverarbeitung" share "bild"), which word
    matching cannot. It also works offline, so it is the default dense backend.
    """
    low, high = ngrams

    def embed(texts: list[str]) -> list[list[float]]:
        vectors = []
        for text in texts:
            padded = " " + re.sub(r"\s+", " ", text.lower()) + " "
            vec = [0.0] * dim
            for n in range(low, high + 1):
                for i in range(len(padded) - n + 1):
                    h = zlib.crc32(padded[i : i + n].encode("utf-8"))
                    vec[h % dim] += 1.0 if (h >> 16) & 1 else -1.0
            vectors.append(vec)
        return vectors

    return embed


def sentence_transformers_embedder(model_name: str = DEFAULT_MODEL, batch_size: int = 32) -> Embedder:
    """Real multilingual embeddings. Needs `pip install sentence-transformers` and a download."""
    try:
        from sentence_transformers import SentenceTransformer
    except ImportError as err:
        raise ImportError("install it with: pip install sentence-transformers") from err
    model = SentenceTransformer(model_name)

    def embed(texts: list[str]) -> list[list[float]]:
        return model.encode(list(texts), batch_size=batch_size, normalize_embeddings=True).tolist()

    return embed
