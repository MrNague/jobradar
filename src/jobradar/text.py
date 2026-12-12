from __future__ import annotations

import re

STOPWORDS = frozenset(
    """
    und oder der die das ein eine einen einem mit für von zu im in am an den dem des ist sind
    wir du dich dir sie ihr auf bei als auch zum zur nach über um es wird werden
    the and or a an of to for with you we is are as on at be by your our
    """.split()
)

_TOKEN = re.compile(r"[a-zäöüß0-9][a-zäöüß0-9+#]*")


def tokenize(text: str) -> list[str]:
    return [t for t in _TOKEN.findall(text.lower()) if t not in STOPWORDS]


def features(text: str) -> list[str]:
    """Unigrams plus bigrams, so that 'machine learning' stays one signal."""
    tokens = tokenize(text)
    return tokens + [f"{a}_{b}" for a, b in zip(tokens, tokens[1:])]


def char_features(text: str, ngrams: tuple[int, int] = (3, 5)) -> list[str]:
    """Character n-grams inside each word, so that word forms and compounds overlap."""
    out: list[str] = []
    for token in tokenize(text):
        padded = f" {token} "
        for n in range(ngrams[0], ngrams[1] + 1):
            out.extend(padded[i : i + n] for i in range(len(padded) - n + 1))
    return out
