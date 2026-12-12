from __future__ import annotations

import base64
import binascii
import os

from fastapi import FastAPI, HTTPException, Query
from pydantic import BaseModel, Field

from . import __version__
from .index import JobIndex
from .matching import rank
from .models import Profile
from .cvtext import CvError, extract_cv_text
from .service import JobRadarService, ServiceError
from .workspace import Workspace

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


class CvUpload(BaseModel):
    filename: str
    data_base64: str


class SessionRequest(BaseModel):
    cv_text: str
    description: str


class TextRequest(BaseModel):
    text: str


class RewriteRequest(BaseModel):
    have: list[str] = Field(default_factory=list)
    name: str = ""


class LetterFields(BaseModel):
    fields: dict[str, str] = Field(default_factory=dict)


def _call(function, *args, **kwargs):
    try:
        return function(*args, **kwargs)
    except ServiceError as err:
        raise HTTPException(status_code=_STATUS.get(err.code, 400), detail=err.message) from None


def create_app(
    index: JobIndex,
    profile: Profile | None = None,
    service: JobRadarService | None = None,
    workspace: Workspace | None = None,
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

    def need_workspace() -> Workspace:
        if workspace is None:
            raise HTTPException(status_code=400, detail="no workspace configured")
        return workspace

    # ---- the guided flow: CV + description -> ranking -> ATS -> letter ----

    @app.post("/cv/extract")
    def cv_extract(request: CvUpload, lang: str = "en") -> dict:
        try:
            data = base64.b64decode(request.data_base64, validate=True)
        except (binascii.Error, ValueError):
            raise HTTPException(status_code=400, detail="the file could not be decoded") from None
        try:
            return {"text": extract_cv_text(request.filename, data, lang)}
        except CvError as err:
            raise HTTPException(status_code=400, detail=str(err)) from None

    @app.post("/sessions")
    def create_session(request: SessionRequest, lang: str = "en") -> dict:
        return _call(need_workspace().create, request.cv_text, request.description, lang)

    @app.get("/sessions/{sid}")
    def session_overview(sid: str, lang: str = "en") -> dict:
        return _call(need_workspace().overview, sid, lang)

    @app.get("/sessions/{sid}/ranking")
    def session_ranking(sid: str, include_poor: bool = False, lang: str = "en") -> dict:
        return _call(need_workspace().ranking, sid, include_poor, lang)

    @app.get("/sessions/{sid}/postings/{pid}")
    def session_posting(sid: str, pid: str, lang: str = "en") -> dict:
        return _call(need_workspace().posting, sid, pid, lang)

    @app.put("/sessions/{sid}/postings/{pid}/text")
    def session_paste(sid: str, pid: str, request: TextRequest, lang: str = "en") -> dict:
        return _call(need_workspace().paste_text, sid, pid, request.text, lang)

    @app.get("/sessions/{sid}/postings/{pid}/ats")
    def session_ats(sid: str, pid: str, lang: str = "en") -> dict:
        return _call(need_workspace().ats, sid, pid, lang)

    @app.get("/sessions/{sid}/postings/{pid}/rewrite")
    def session_rewrite_questions(sid: str, pid: str, lang: str = "en") -> dict:
        return _call(need_workspace().rewrite_questions, sid, pid, lang)

    @app.post("/sessions/{sid}/postings/{pid}/rewrite")
    def session_rewrite(sid: str, pid: str, request: RewriteRequest, lang: str = "en") -> dict:
        return _call(need_workspace().rewrite, sid, pid, request.have, request.name, lang)

    @app.post("/sessions/{sid}/postings/{pid}/rewrite/confirm")
    def session_rewrite_confirm(sid: str, pid: str, request: TextRequest, lang: str = "en") -> dict:
        return _call(need_workspace().confirm_cv, sid, pid, request.text, lang)

    @app.get("/sessions/{sid}/postings/{pid}/letter-form")
    def session_letter_form(sid: str, pid: str, lang: str = "en") -> dict:
        return _call(need_workspace().letter_form, sid, pid, lang)

    @app.post("/sessions/{sid}/postings/{pid}/letter")
    def session_letter(sid: str, pid: str, request: LetterFields, lang: str = "en") -> dict:
        return _call(need_workspace().letter, sid, pid, request.fields, lang)

    return app
