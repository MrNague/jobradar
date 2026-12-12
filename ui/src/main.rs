//! JobRadar web interface.
//!
//! This program is a small web server written in Rust. It does no job-search
//! work itself: it asks the JobRadar API (Python) for data, turns the answers
//! into HTML pages, and sends your choices back. Nothing leaves your computer
//! except the e-mail you confirm.
//!
//! The guided flow (profile, radar, ranking, CV and ATS, letter) is in `pages.rs`;
//! the older single-page list with the send-by-e-mail editor lives under /classic.
//!
//! Environment variables:
//!   JOBRADAR_API  address of the Python API   (default http://127.0.0.1:8000)
//!   JOBRADAR_UI   address this server listens on (default 127.0.0.1:3000)

mod api;
mod form;
mod html;
mod i18n;
mod pages;
mod text;
mod theme;

use std::env;

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::http::header::SET_COOKIE;
use axum::response::{AppendHeaders, Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;

use crate::api::{Api, ApiError};
use crate::form::Form;
use crate::i18n::{country_lang, Lang, Ui};
use crate::text::urlenc;
use crate::html::EditorValues;

/// Shared by every request. `Clone` is cheap: the HTTP client is reference counted.
#[derive(Clone)]
struct AppState {
    api: Api,
    ui_addr: String,
}

/// An error that can be shown to the user as a page.
struct UiError {
    status: StatusCode,
    message: String,
}

impl IntoResponse for UiError {
    fn into_response(self) -> Response {
        (self.status, Html(html::error_page(&self.message))).into_response()
    }
}

/// Lets handlers write `state.api.postings(..).await?` and have an API error
/// turned into a UiError automatically.
impl From<ApiError> for UiError {
    fn from(err: ApiError) -> Self {
        let status = match &err {
            ApiError::Status { status, .. } => {
                StatusCode::from_u16(*status).unwrap_or(StatusCode::BAD_GATEWAY)
            }
            ApiError::Unreachable(_) | ApiError::Invalid(_) => StatusCode::BAD_GATEWAY,
        };
        UiError {
            status,
            message: err.to_string(),
        }
    }
}

/// Protection against other web sites: a form that did not come from this
/// server's own pages is refused. Browsers always send an `Origin` header with
/// a POST, and a page on another site cannot change it.
fn guard(state: &AppState, headers: &HeaderMap) -> Result<(), UiError> {
    let origin = headers.get("origin").and_then(|v| v.to_str().ok());
    let mut allowed = vec![format!("http://{}", state.ui_addr)];
    if let Some(port) = state.ui_addr.strip_prefix("127.0.0.1:") {
        allowed.push(format!("http://localhost:{port}"));
    }
    match origin {
        Some(o) if allowed.iter().any(|a| a == o) => Ok(()),
        _ => Err(UiError {
            status: StatusCode::FORBIDDEN,
            message: "this request did not come from the JobRadar pages and was refused".to_string(),
        }),
    }
}

fn editor_values(form: &Form) -> EditorValues {
    EditorValues {
        to: form.text("to"),
        subject: form.text("subject"),
        // Browsers send line breaks as \r\n inside text areas.
        body: form.text("body").replace("\r\n", "\n"),
        selected: form.all("attachment"),
    }
}

#[derive(Deserialize)]
struct HomeQuery {
    q: Option<String>,
    all: Option<String>,
}

async fn home(
    State(state): State<AppState>,
    Query(query): Query<HomeQuery>,
) -> Result<Html<String>, UiError> {
    let include_poor = query.all.as_deref() == Some("1");
    let q = query.q.unwrap_or_default();
    let postings = state.api.postings(0.0, include_poor).await?;
    let hits = if q.trim().chars().count() >= 2 {
        Some(state.api.search(q.trim(), 5).await?)
    } else {
        None
    };
    Ok(Html(html::dashboard_page(
        &postings,
        &q,
        include_poor,
        hits.as_deref(),
    )))
}

async fn show_posting(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Html<String>, UiError> {
    let posting = state.api.posting(&id).await?;
    Ok(Html(html::posting_page(&posting)))
}

/// Asks the API to write a first version and opens it in the editor.
async fn write_letter(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Html<String>, UiError> {
    guard(&state, &headers)?;
    let form = Form::parse(&body);
    let style = if form.get("style") == Some("letter") {
        "letter"
    } else {
        "email"
    };
    let letter = state.api.letter(&id, style).await?;
    let posting = state.api.posting(&id).await?;
    let available = state.api.attachments().await?;
    let values = EditorValues {
        to: posting.emails.first().cloned().unwrap_or_default(),
        subject: letter.subject,
        body: letter.body,
        selected: Vec::new(),
    };
    Ok(Html(html::editor_page(&posting, &values, &available, None)))
}

/// Reopens the editor with what the user had typed ("Change something").
async fn edit(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Html<String>, UiError> {
    guard(&state, &headers)?;
    let values = editor_values(&Form::parse(&body));
    let posting = state.api.posting(&id).await?;
    let available = state.api.attachments().await?;
    Ok(Html(html::editor_page(&posting, &values, &available, None)))
}

/// Asks the API for the exact e-mail. Nothing is sent here.
async fn preview(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Html<String>, UiError> {
    guard(&state, &headers)?;
    let values = editor_values(&Form::parse(&body));
    let posting = state.api.posting(&id).await?;
    match state
        .api
        .preview(&id, &values.to, &values.subject, &values.body, &values.selected)
        .await
    {
        Ok(preview) => Ok(Html(html::preview_page(&posting, &values, &preview))),
        // The API says the input is invalid: show the editor again with the message.
        Err(ApiError::Status {
            status: 400,
            message,
        }) => {
            let available = state.api.attachments().await?;
            Ok(Html(html::editor_page(
                &posting,
                &values,
                &available,
                Some(&message),
            )))
        }
        Err(other) => Err(other.into()),
    }
}

/// The only route that sends. It needs the id of a preview the user has seen.
async fn send(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Html<String>, UiError> {
    guard(&state, &headers)?;
    let form = Form::parse(&body);
    let sent = state.api.send(form.get("preview_id").unwrap_or("")).await?;
    Ok(Html(html::sent_page(&sent)))
}


// ---- the guided flow ---------------------------------------------------------
//
// Every page of the flow lives under /s/<session>. GET routes only read.
// POST routes check the Origin header first (see `guard`).
// The language comes from two cookies (`lang`, `country`); English by default.

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    let all = headers.get("cookie")?.to_str().ok()?;
    for part in all.split(';') {
        if let Some((key, value)) = part.trim().split_once('=') {
            if key == name {
                return Some(value.to_string());
            }
        }
    }
    None
}

fn ui_from(headers: &HeaderMap) -> Ui {
    let lang = cookie_value(headers, "lang")
        .and_then(|c| Lang::from_code(&c))
        .unwrap_or(Lang::En);
    let country = cookie_value(headers, "country")
        .filter(|c| country_lang(c).is_some())
        .unwrap_or_default();
    Ui { lang, country }
}

/// The path (and query) of the page the user came from, so that the language
/// switch returns there. Anything that is not a path on this site becomes "/".
fn back_path(headers: &HeaderMap) -> String {
    let referer = headers.get("referer").and_then(|v| v.to_str().ok()).unwrap_or("");
    if let Some(rest) = referer.split_once("://").map(|(_, r)| r) {
        if let Some(pos) = rest.find('/') {
            let path = &rest[pos..];
            if !path.starts_with("//") && !path.starts_with("/lang") && !path.contains('\n') && !path.contains('\r') {
                return path.to_string();
            }
        }
    }
    "/".to_string()
}

#[derive(Deserialize)]
struct LangQuery {
    lang: Option<String>,
    country: Option<String>,
}

/// Remembers the language (or the country, which selects its language) and
/// returns to the page the user was on.
async fn set_language(headers: HeaderMap, Query(query): Query<LangQuery>) -> Response {
    let back = back_path(&headers);
    let mut cookies: Vec<(axum::http::HeaderName, String)> = Vec::new();
    let year = "Path=/; Max-Age=31536000; SameSite=Lax";
    if let Some(code) = query.country.as_deref() {
        if let Some(lang) = country_lang(code) {
            cookies.push((SET_COOKIE, format!("country={code}; {year}")));
            cookies.push((SET_COOKIE, format!("lang={}; {year}", lang.code())));
        }
    } else if let Some(lang) = query.lang.as_deref().and_then(Lang::from_code) {
        cookies.push((SET_COOKIE, format!("lang={}; {year}", lang.code())));
    }
    (AppendHeaders(cookies), Redirect::to(&back)).into_response()
}

async fn landing(headers: HeaderMap) -> Html<String> {
    Html(pages::landing_page(&ui_from(&headers)))
}

async fn onboarding(headers: HeaderMap) -> Html<String> {
    Html(pages::onboarding_page(&ui_from(&headers), "", "", None))
}

/// Receives the CV and the description, lets the API search, then opens the radar.
async fn start(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, UiError> {
    guard(&state, &headers)?;
    let ui = ui_from(&headers);
    let api = state.api.with_lang(ui.lang.code());
    let form = Form::parse(&body);
    let cv = form.text("cv_text").replace("\r\n", "\n");
    let description = form.text("description").replace("\r\n", "\n");
    match api.create_session(&cv, &description).await {
        Ok(info) => Ok(Redirect::to(&format!("/s/{}", urlenc(&info.id))).into_response()),
        // The input is not valid (CV too short...): show the first page again, text kept.
        Err(ApiError::Status {
            status: 400,
            message,
        }) => Ok(Html(pages::onboarding_page(&ui, &cv, &description, Some(&message))).into_response()),
        Err(other) => Err(other.into()),
    }
}

/// The browser sends the CV file here (name + base64); the API reads it and
/// answers with its text, which fills the text box.
async fn cv_extract(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(err) = guard(&state, &headers) {
        return (err.status, Json(json!({ "error": err.message }))).into_response();
    }
    let api = state.api.with_lang(ui_from(&headers).lang.code());
    match api.extract_cv(body.to_vec()).await {
        Ok(value) => Json(value).into_response(),
        Err(ApiError::Status { status, message }) => (
            StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_REQUEST),
            Json(json!({ "error": message })),
        )
            .into_response(),
        Err(other) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": other.to_string() })),
        )
            .into_response(),
    }
}

async fn radar(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(sid): Path<String>,
) -> Result<Html<String>, UiError> {
    let ui = ui_from(&headers);
    let info = state.api.with_lang(ui.lang.code()).session(&sid).await?;
    Ok(Html(pages::radar_page(&ui, &info)))
}

#[derive(Deserialize)]
struct RankingQuery {
    all: Option<String>,
}

async fn ranking(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(sid): Path<String>,
    Query(query): Query<RankingQuery>,
) -> Result<Html<String>, UiError> {
    let ui = ui_from(&headers);
    let all = query.all.as_deref() == Some("1");
    let ranking = state.api.with_lang(ui.lang.code()).ranking(&sid, all).await?;
    Ok(Html(pages::ranking_page(&ui, &sid, &ranking, all)))
}

async fn job(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((sid, pid)): Path<(String, String)>,
) -> Result<Html<String>, UiError> {
    let ui = ui_from(&headers);
    let posting = state
        .api
        .with_lang(ui.lang.code())
        .session_posting(&sid, &pid)
        .await?;
    Ok(Html(pages::job_page(&ui, &sid, &posting, None)))
}

/// Saves the pasted description, then shows the CV analysis.
async fn save_text(
    State(state): State<AppState>,
    Path((sid, pid)): Path<(String, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, UiError> {
    guard(&state, &headers)?;
    let ui = ui_from(&headers);
    let api = state.api.with_lang(ui.lang.code());
    let form = Form::parse(&body);
    let text = form.text("text").replace("\r\n", "\n");
    match api.paste_text(&sid, &pid, &text).await {
        Ok(_) => Ok(Redirect::to(&format!("/s/{}/p/{}/cv", urlenc(&sid), urlenc(&pid))).into_response()),
        Err(ApiError::Status {
            status: 400,
            message,
        }) => {
            let posting = api.session_posting(&sid, &pid).await?;
            Ok(Html(pages::job_page(&ui, &sid, &posting, Some(&message))).into_response())
        }
        Err(other) => Err(other.into()),
    }
}

async fn cv_analysis(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((sid, pid)): Path<(String, String)>,
) -> Result<Response, UiError> {
    let ui = ui_from(&headers);
    let api = state.api.with_lang(ui.lang.code());
    match api.ats(&sid, &pid).await {
        Ok(report) => {
            let posting = api.session_posting(&sid, &pid).await?;
            Ok(Html(pages::ats_page(&ui, &sid, &pid, &posting.title, &report)).into_response())
        }
        // No description pasted yet: go back to the page that asks for it.
        Err(ApiError::Status { status: 400, .. }) => Ok(Redirect::to(&format!(
            "/s/{}/p/{}",
            urlenc(&sid),
            urlenc(&pid)
        ))
        .into_response()),
        Err(other) => Err(other.into()),
    }
}

/// Step 4b: asks which missing requirements the user really has.
async fn rewrite_form(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((sid, pid)): Path<(String, String)>,
) -> Result<Response, UiError> {
    let ui = ui_from(&headers);
    match state.api.with_lang(ui.lang.code()).rewrite_questions(&sid, &pid).await {
        Ok(q) => Ok(Html(pages::rewrite_questions_page(&ui, &sid, &pid, &q)).into_response()),
        Err(ApiError::Status { status: 400, .. }) => {
            Ok(Redirect::to(&format!("/s/{}/p/{}", urlenc(&sid), urlenc(&pid))).into_response())
        }
        Err(other) => Err(other.into()),
    }
}

/// Builds the new CV from the ticked skills. The user checks it on the next page.
async fn rewrite_run(
    State(state): State<AppState>,
    Path((sid, pid)): Path<(String, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Html<String>, UiError> {
    guard(&state, &headers)?;
    let ui = ui_from(&headers);
    let api = state.api.with_lang(ui.lang.code());
    let form = Form::parse(&body);
    let have = form.all("have");
    let result = api.rewrite(&sid, &pid, &have, &form.text("name")).await?;
    let posting = api.session_posting(&sid, &pid).await?;
    Ok(Html(pages::rewrite_draft_page(&ui, &sid, &pid, &posting.title, &result)))
}

/// The user confirmed the CV: store it and go on to the drafted letter.
async fn rewrite_confirm(
    State(state): State<AppState>,
    Path((sid, pid)): Path<(String, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, UiError> {
    guard(&state, &headers)?;
    let ui = ui_from(&headers);
    let api = state.api.with_lang(ui.lang.code());
    let form = Form::parse(&body);
    let text = form.text("text").replace("\r\n", "\n");
    match api.confirm_cv(&sid, &pid, &text).await {
        Ok(_) => Ok(Redirect::to(&format!("/s/{}/p/{}/letter", urlenc(&sid), urlenc(&pid))).into_response()),
        // Text too short: back to the questions rather than losing the user in an error page.
        Err(ApiError::Status { status: 400, .. }) => {
            Ok(Redirect::to(&format!("/s/{}/p/{}/rewrite", urlenc(&sid), urlenc(&pid))).into_response())
        }
        Err(other) => Err(other.into()),
    }
}

async fn letter_form(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((sid, pid)): Path<(String, String)>,
) -> Result<Html<String>, UiError> {
    let ui = ui_from(&headers);
    let form = state.api.with_lang(ui.lang.code()).letter_form(&sid, &pid).await?;
    Ok(Html(pages::letter_page(&ui, &sid, &pid, &form, None)))
}

/// Builds the letter from the fields the user filled in. Nothing is sent.
async fn write_flow_letter(
    State(state): State<AppState>,
    Path((sid, pid)): Path<(String, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Html<String>, UiError> {
    guard(&state, &headers)?;
    let ui = ui_from(&headers);
    let api = state.api.with_lang(ui.lang.code());
    let form = Form::parse(&body);
    let mut fields = std::collections::HashMap::new();
    for (key, value) in form.entries() {
        fields.insert(key.clone(), value.replace("\r\n", "\n"));
    }
    let out = api.write_letter(&sid, &pid, &fields).await?;
    let blank = api.letter_form(&sid, &pid).await?;
    Ok(Html(pages::letter_page(&ui, &sid, &pid, &blank, Some(&out))))
}

#[tokio::main]
async fn main() {
    let api_base = env::var("JOBRADAR_API").unwrap_or_else(|_| "http://127.0.0.1:8000".to_string());
    let ui_addr = env::var("JOBRADAR_UI").unwrap_or_else(|_| "127.0.0.1:3000".to_string());

    let state = AppState {
        api: Api::new(api_base.clone()),
        ui_addr: ui_addr.clone(),
    };

    let app = Router::new()
        .route("/", get(landing))
        .route("/lang", get(set_language))
        .route("/start", get(onboarding).post(start))
        .route("/cv-extract", post(cv_extract))
        .route("/s/:sid", get(radar))
        .route("/s/:sid/ranking", get(ranking))
        .route("/s/:sid/p/:pid", get(job))
        .route("/s/:sid/p/:pid/text", post(save_text))
        .route("/s/:sid/p/:pid/cv", get(cv_analysis))
        .route("/s/:sid/p/:pid/rewrite", get(rewrite_form).post(rewrite_run))
        .route("/s/:sid/p/:pid/rewrite/confirm", post(rewrite_confirm))
        .route("/s/:sid/p/:pid/letter", get(letter_form).post(write_flow_letter))
        .route("/classic", get(home))
        .route("/posting/:id", get(show_posting))
        .route("/posting/:id/letter", post(write_letter))
        .route("/posting/:id/edit", post(edit))
        .route("/posting/:id/preview", post(preview))
        .route("/send", post(send))
        .layer(DefaultBodyLimit::max(8_000_000))
        .with_state(state);

    let listener = match tokio::net::TcpListener::bind(&ui_addr).await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("cannot listen on {ui_addr}: {err}");
            std::process::exit(1);
        }
    };
    println!("JobRadar UI on http://{ui_addr} (API: {api_base})");
    if let Err(err) = axum::serve(listener, app).await {
        eprintln!("server stopped: {err}");
        std::process::exit(1);
    }
}
