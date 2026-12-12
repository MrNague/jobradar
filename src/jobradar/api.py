from __future__ import annotations

import os

from fastapi import FastAPI, HTTPException, Query
from pydantic import BaseModel, Field

from . import __version__
from .index import JobIndex
from .matching import rank
from .models import Profile
from .service import JobRadarService, ServiceError

_STATUS = {"not_found": 404, "invalid": 400, "conflict": 409, "unavailable": 503}


class LetterRequest(BaseModel):
    style: str = "email"


class PreviewRequest(BaseModel):
    to: str
    subject: str
    body: str
    attachments: list[str] = Field(default_factory=list)


class SendRequest(BaseModel):
    preview_id: str


def _call(function, *args, **kwargs):
    try:
        return function(*args, **kwargs)
    except ServiceError as err:
        raise HTTPException(status_code=_STATUS.get(err.code, 400), detail=err.message) from None


def create_app(
    index: JobIndex, profile: Profile | None = None, service: JobRadarService | None = None
) -> FastAPI:
    app = FastAPI(title="JobRadar", version=__version__)
    if service is None and profile is not None:
        service = JobRadarService(
            index,
            profile,
            attachment_dir=os.environ.get("JOBRADAR_ATTACHMENTS"),
            log_path=os.environ.get("JOBRADAR_LOG", "applications.log"),
        )

    def need_service() -> JobRadarService:
        if service is None:
            raise HTTPException(status_code=400, detail="no profile configured")
        return service

    @app.get("/health")
    def health() -> dict:
        return {"status": "ok", "postings": len(index.postings)}

    @app.get("/search")
    def search(q: str = Query(min_length=2), k: int = Query(5, ge=1, le=20)) -> list[dict]:
        results = []
        for hit in index.search(q, k):
            p = index.postings[hit.posting_id]
            results.append(
                {
                    "id": p.id,
                    "title": p.title,
                    "company": p.company,
                    "location": p.location,
                    "url": p.url,
                    "score": round(hit.score, 3),
                    "passage": hit.text,
                }
            )
        return results

    @app.get("/matches")
    def matches(min_score: float = Query(0.3, ge=0.0, le=1.0)) -> list[dict]:
        if profile is None:
            raise HTTPException(status_code=400, detail="no profile configured")
        out = []
        for r in rank(index, profile, min_score):
            p = index.postings[r.posting_id]
            out.append(
                {
                    "id": p.id,
                    "title": p.title,
                    "company": p.company,
                    "score": r.score,
                    "matched": list(r.matched),
                    "gaps": list(r.gaps),
                    "notes": list(r.notes),
                }
            )
        return out

    @app.get("/postings")
    def postings(
        min_score: float = Query(0.0, ge=0.0, le=1.0), include_poor: bool = False
    ) -> list[dict]:
        return need_service().list_postings(min_score, include_poor)

    @app.get("/postings/{posting_id}")
    def posting(posting_id: str) -> dict:
        return _call(need_service().get_posting, posting_id)

    @app.post("/postings/{posting_id}/letter")
    def letter(posting_id: str, request: LetterRequest) -> dict:
        return _call(need_service().make_letter, posting_id, request.style)

    @app.post("/postings/{posting_id}/preview")
    def preview(posting_id: str, request: PreviewRequest) -> dict:
        return _call(
            need_service().preview,
            posting_id,
            request.to,
            request.subject,
            request.body,
            request.attachments,
        )

    @app.post("/send")
    def send(request: SendRequest) -> dict:
        return _call(need_service().send, request.preview_id)

    @app.get("/attachments")
    def attachments() -> list[str]:
        return need_service().attachments()

    return app
