from __future__ import annotations

import re


def chunk_text(text: str, max_chars: int = 500, overlap: int = 80) -> list[str]:
    """Split text into chunks of at most max_chars characters.

    Lines are packed together while they fit. A single line that is longer
    than max_chars is cut into windows that overlap by `overlap` characters.
    """
    if max_chars <= 0 or overlap < 0 or overlap >= max_chars:
        raise ValueError("need max_chars > 0 and 0 <= overlap < max_chars")

    lines = [re.sub(r"[ \t]+", " ", ln).strip() for ln in text.replace("\r", "").split("\n")]
    lines = [ln for ln in lines if ln]

    chunks: list[str] = []
    current = ""
    for line in lines:
        if len(line) > max_chars:
            if current:
                chunks.append(current)
                current = ""
            step = max_chars - overlap
            start = 0
            while True:
                piece = line[start : start + max_chars].strip()
                if piece:
                    chunks.append(piece)
                if start + max_chars >= len(line):
                    break
                start += step
            continue
        candidate = f"{current}\n{line}" if current else line
        if len(candidate) <= max_chars:
            current = candidate
        else:
            chunks.append(current)
            current = line
    if current:
        chunks.append(current)
    return chunks
