from __future__ import annotations

from typing import Callable

from .index import JobIndex


def answer(
    question: str,
    index: JobIndex,
    k: int = 3,
    llm: Callable[[str], str] | None = None,
) -> str:
    """Answer a question from the most relevant passages.

    With an `llm` callable the passages become the context of a prompt.
    Without one the answer is extractive: the best passages, with their source.
    """
    hits = index.search(question, k)
    if not hits:
        return "Keine passenden Stellen gefunden."

    if llm is not None:
        context = "\n\n".join(
            f"[{i}] {index.postings[h.posting_id].title} ({index.postings[h.posting_id].company}): {h.text}"
            for i, h in enumerate(hits, 1)
        )
        prompt = (
            "Beantworte die Frage nur mit Hilfe der Stellenanzeigen unten. "
            "Nenne die Quelle mit der Nummer in eckigen Klammern. "
            "Wenn die Antwort nicht in den Anzeigen steht, sage das.\n\n"
            f"Anzeigen:\n{context}\n\nFrage: {question}"
        )
        return llm(prompt)

    lines = []
    for i, h in enumerate(hits, 1):
        p = index.postings[h.posting_id]
        lines.append(f"{i}. {p.title} ({p.company}, {p.location}) [{h.score:.2f}]\n   {h.text}")
    return "\n".join(lines)
