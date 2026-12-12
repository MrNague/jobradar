"""Get the text out of a CV file.

A .txt or .md file is decoded directly. A PDF needs the optional `pypdf`
package (`pip install pypdf`); without it the caller is told to paste the text.
The extracted text is shown to the user, who can correct it before it is used.
"""
from __future__ import annotations

import io

MAX_BYTES = 5_000_000


class CvError(Exception):
    """The file cannot be read; the message says what to do instead."""


def extract_cv_text(filename: str, data: bytes) -> str:
    if len(data) > MAX_BYTES:
        raise CvError("the file is larger than 5 MB")
    if not data:
        raise CvError("the file is empty")
    name = filename.lower()
    if name.endswith((".txt", ".md")):
        for encoding in ("utf-8", "cp1252"):
            try:
                return data.decode(encoding).strip()
            except UnicodeDecodeError:
                continue
        raise CvError("cannot decode the text file")
    if name.endswith(".pdf") or data[:5] == b"%PDF-":
        try:
            from pypdf import PdfReader
        except ImportError:
            raise CvError(
                "reading PDFs needs the 'pypdf' package (pip install pypdf); "
                "or paste the text of your CV into the box"
            ) from None
        try:
            reader = PdfReader(io.BytesIO(data))
            text = "\n".join((page.extract_text() or "") for page in reader.pages)
        except Exception as err:  # pypdf raises many kinds of errors on damaged files
            raise CvError(f"cannot read this PDF ({err}); paste the text instead") from None
        text = text.strip()
        if not text:
            raise CvError("this PDF has no text layer (a scan?); paste the text instead")
        return text
    raise CvError("use a .pdf, .txt or .md file, or paste the text")
