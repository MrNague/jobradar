#![allow(dead_code)] // some response fields are parsed for completeness but not shown yet

//! Talks to the JobRadar API (the Python side) over HTTP.
//!
//! The types below describe the JSON the API sends. A field marked
//! `#[serde(default)]` may be missing or null; Rust then uses an empty value
//! instead of failing.

use std::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::text::urlenc;

#[derive(Debug)]
pub enum ApiError {
    /// The API could not be reached at all (not started, wrong address).
    Unreachable(String),
    /// The API answered with an error status and a message.
    Status { status: u16, message: String },
    /// The API answered, but not with the JSON we expected.
    Invalid(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApiError::Unreachable(e) => write!(
                f,
                "cannot reach the JobRadar API ({e}). Is it running? Start it with: python -m uvicorn jobradar.server:app --host 127.0.0.1 --port 8000"
            ),
            ApiError::Status { status, message } => {
                write!(f, "the API answered {status}: {message}")
            }
            ApiError::Invalid(e) => write!(f, "unexpected answer from the API: {e}"),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Fit {
    pub verdict: String,
    #[serde(default)]
    pub reasons: Vec<String>,
    #[serde(default)]
    pub headline: String,
    #[serde(default)]
    pub onsite_city: String,
    #[serde(default)]
    pub mobile_possible: bool,
    #[serde(default)]
    pub hours_max: Option<u32>,
    #[serde(default)]
    pub master_required: bool,
    #[serde(default)]
    pub german_required: bool,
    #[serde(default)]
    pub pay_hint: String,
}

#[derive(Debug, Deserialize)]
pub struct Posting {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub company: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub remote: bool,
    #[serde(default)]
    pub url: String,
    pub score: f64,
    #[serde(default)]
    pub matched: Vec<String>,
    #[serde(default)]
    pub gaps: Vec<String>,
    #[serde(default)]
    pub notes: Vec<String>,
    pub fit: Fit,
    #[serde(default)]
    pub applied: bool,
    /// Only present in the detail view.
    #[serde(default)]
    pub description: String,
    /// Only present in the detail view.
    #[serde(default)]
    pub emails: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct SearchHit {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub company: String,
    #[serde(default)]
    pub location: String,
    pub score: f64,
    pub passage: String,
}

#[derive(Debug, Deserialize)]
pub struct Letter {
    pub subject: String,
    pub body: String,
}

#[derive(Debug, Deserialize)]
pub struct Preview {
    pub preview_id: String,
    pub preview: String,
    #[serde(default)]
    pub warnings: Vec<String>,
    pub can_send: bool,
}

#[derive(Debug, Deserialize)]
pub struct Sent {
    pub status: String,
    pub to: String,
}

#[derive(Serialize)]
struct LetterRequest<'a> {
    style: &'a str,
}

#[derive(Serialize)]
struct PreviewRequest<'a> {
    to: &'a str,
    subject: &'a str,
    body: &'a str,
    attachments: &'a [String],
}

#[derive(Serialize)]
struct SendRequest<'a> {
    preview_id: &'a str,
}

#[derive(Clone)]
pub struct Api {
    client: reqwest::Client,
    base: String,
    /// Language of the messages the API writes ("en", "fr" or "de").
    lang: String,
}

impl Api {
    pub fn new(base: String) -> Api {
        Api {
            client: reqwest::Client::new(),
            base: base.trim_end_matches('/').to_string(),
            lang: "en".to_string(),
        }
    }

    /// A copy of this client whose requests ask for messages in `lang`.
    pub fn with_lang(&self, lang: &str) -> Api {
        Api {
            lang: lang.to_string(),
            ..self.clone()
        }
    }

    /// Turns a response into the wanted type, or into a readable error.
    async fn read<T: DeserializeOwned>(&self, response: reqwest::Response) -> Result<T, ApiError> {
        let status = response.status();
        if status.is_success() {
            return response
                .json::<T>()
                .await
                .map_err(|e| ApiError::Invalid(e.to_string()));
        }
        let text = response.text().await.unwrap_or_default();
        // FastAPI puts its message under "detail".
        let message = match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(value) => match value.get("detail") {
                Some(serde_json::Value::String(s)) => s.clone(),
                Some(other) => other.to_string(),
                None => text.clone(),
            },
            Err(_) => text.clone(),
        };
        Err(ApiError::Status {
            status: status.as_u16(),
            message,
        })
    }

    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T, ApiError> {
        let response = self
            .client
            .get(format!("{}{}", self.base, path))
            .query(query)
            .query(&[("lang", self.lang.as_str())])
            .send()
            .await
            .map_err(|e| ApiError::Unreachable(e.to_string()))?;
        self.read(response).await
    }

    async fn post<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        let response = self
            .client
            .post(format!("{}{}", self.base, path))
            .query(&[("lang", self.lang.as_str())])
            .json(body)
            .send()
            .await
            .map_err(|e| ApiError::Unreachable(e.to_string()))?;
        self.read(response).await
    }

    pub async fn postings(
        &self,
        min_score: f64,
        include_poor: bool,
    ) -> Result<Vec<Posting>, ApiError> {
        let min = min_score.to_string();
        let poor = include_poor.to_string();
        self.get(
            "/postings",
            &[("min_score", min.as_str()), ("include_poor", poor.as_str())],
        )
        .await
    }

    pub async fn posting(&self, id: &str) -> Result<Posting, ApiError> {
        self.get(&format!("/postings/{}", urlenc(id)), &[]).await
    }

    pub async fn search(&self, query: &str, k: u32) -> Result<Vec<SearchHit>, ApiError> {
        let k = k.to_string();
        self.get("/search", &[("q", query), ("k", k.as_str())]).await
    }

    pub async fn letter(&self, id: &str, style: &str) -> Result<Letter, ApiError> {
        self.post(
            &format!("/postings/{}/letter", urlenc(id)),
            &LetterRequest { style },
        )
        .await
    }

    pub async fn preview(
        &self,
        id: &str,
        to: &str,
        subject: &str,
        body: &str,
        attachments: &[String],
    ) -> Result<Preview, ApiError> {
        self.post(
            &format!("/postings/{}/preview", urlenc(id)),
            &PreviewRequest {
                to,
                subject,
                body,
                attachments,
            },
        )
        .await
    }

    pub async fn send(&self, preview_id: &str) -> Result<Sent, ApiError> {
        self.post("/send", &SendRequest { preview_id }).await
    }

    pub async fn attachments(&self) -> Result<Vec<String>, ApiError> {
        self.get("/attachments", &[]).await
    }
}

// ---- the guided flow: CV + description -> ranking -> ATS -> letter ----

#[derive(Debug, Deserialize, Default)]
pub struct Understood {
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub place: String,
    #[serde(default)]
    pub hours: u32,
    #[serde(default)]
    pub remote_ok: bool,
    #[serde(default)]
    pub kind: String,
}

#[derive(Debug, Deserialize)]
pub struct Listed {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub company: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub remote: bool,
    #[serde(default)]
    pub url: String,
}

#[derive(Debug, Deserialize)]
pub struct SessionInfo {
    pub id: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub notice: String,
    #[serde(default)]
    pub count: u32,
    #[serde(default)]
    pub queries: Vec<String>,
    #[serde(default)]
    pub understood: Understood,
    /// Only present in the overview, not right after creation.
    #[serde(default)]
    pub postings: Vec<Listed>,
}

#[derive(Debug, Deserialize)]
pub struct RankRow {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub company: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub remote: bool,
    #[serde(default)]
    pub url: String,
    pub percent: u32,
    #[serde(default)]
    pub matched: Vec<String>,
    #[serde(default)]
    pub gaps: Vec<String>,
    #[serde(default)]
    pub notes: Vec<String>,
    #[serde(default)]
    pub verdict: String,
    #[serde(default)]
    pub reasons: Vec<String>,
    #[serde(default)]
    pub has_text: bool,
}

#[derive(Debug, Deserialize)]
pub struct Ranking {
    #[serde(default)]
    pub count: u32,
    #[serde(default)]
    pub hidden: u32,
    #[serde(default)]
    pub notice: String,
    #[serde(default)]
    pub rows: Vec<RankRow>,
}

#[derive(Debug, Deserialize)]
pub struct PostingView {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub company: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub remote: bool,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub has_text: bool,
    #[serde(default)]
    pub verdict: String,
    #[serde(default)]
    pub reasons: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Check {
    pub label: String,
    pub ok: bool,
    #[serde(default)]
    pub tip: String,
}

#[derive(Debug, Deserialize)]
pub struct AtsReport {
    pub score: u32,
    #[serde(default)]
    pub found: Vec<String>,
    #[serde(default)]
    pub missing_tech: Vec<String>,
    #[serde(default)]
    pub add_to_cv: Vec<String>,
    #[serde(default)]
    pub gaps: Vec<String>,
    #[serde(default)]
    pub missing_other: Vec<String>,
    #[serde(default)]
    pub checks: Vec<Check>,
    #[serde(default)]
    pub tips: Vec<String>,
    #[serde(default)]
    pub summary_suggestion: String,
}

#[derive(Debug, Deserialize)]
pub struct PostingRef {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub company: String,
}

#[derive(Debug, Deserialize)]
pub struct FieldSpec {
    pub key: String,
    pub label: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub hint: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub value: String,
}

#[derive(Debug, Deserialize)]
pub struct MatchInfo {
    pub percent: u32,
    #[serde(default)]
    pub ready: bool,
    #[serde(default)]
    pub threshold: u32,
    #[serde(default)]
    pub missing: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct LetterForm {
    pub posting: PostingRef,
    #[serde(default)]
    pub fields: Vec<FieldSpec>,
    #[serde(default, rename = "match")]
    pub match_info: Option<MatchInfo>,
}

#[derive(Debug, Deserialize)]
pub struct RewriteQuestions {
    pub posting: PostingRef,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub match_before: u32,
    #[serde(default)]
    pub ask: Vec<String>,
    #[serde(default)]
    pub auto: Vec<String>,
    #[serde(default)]
    pub have: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct RewriteResult {
    pub draft: String,
    #[serde(default)]
    pub match_before: u32,
    #[serde(default)]
    pub match_after: u32,
    #[serde(default)]
    pub ready: bool,
    #[serde(default)]
    pub added: Vec<String>,
    #[serde(default)]
    pub skipped: Vec<String>,
}

#[derive(Serialize)]
struct RewriteRequest<'a> {
    have: &'a [String],
    name: &'a str,
}

#[derive(Debug, Deserialize)]
pub struct LetterOut {
    pub subject: String,
    pub body: String,
    #[serde(default)]
    pub missing: Vec<String>,
    pub posting: PostingRef,
    #[serde(default)]
    pub fields: Vec<FieldSpec>,
}

#[derive(Serialize)]
struct SessionRequest<'a> {
    cv_text: &'a str,
    description: &'a str,
}

#[derive(Serialize)]
struct TextRequest<'a> {
    text: &'a str,
}

#[derive(Serialize)]
struct FieldsRequest<'a> {
    fields: &'a std::collections::HashMap<String, String>,
}

impl Api {
    async fn put<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        let response = self
            .client
            .put(format!("{}{}", self.base, path))
            .query(&[("lang", self.lang.as_str())])
            .json(body)
            .send()
            .await
            .map_err(|e| ApiError::Unreachable(e.to_string()))?;
        self.read(response).await
    }

    /// Forwards the browser's JSON (file name + base64 data) untouched; the
    /// Python side reads the file and answers with its text.
    pub async fn extract_cv(&self, body: Vec<u8>) -> Result<serde_json::Value, ApiError> {
        let response = self
            .client
            .post(format!("{}/cv/extract", self.base))
            .query(&[("lang", self.lang.as_str())])
            .header("content-type", "application/json")
            .body(body)
            .send()
            .await
            .map_err(|e| ApiError::Unreachable(e.to_string()))?;
        self.read(response).await
    }

    pub async fn create_session(
        &self,
        cv_text: &str,
        description: &str,
    ) -> Result<SessionInfo, ApiError> {
        self.post(
            "/sessions",
            &SessionRequest {
                cv_text,
                description,
            },
        )
        .await
    }

    pub async fn session(&self, sid: &str) -> Result<SessionInfo, ApiError> {
        self.get(&format!("/sessions/{}", urlenc(sid)), &[]).await
    }

    pub async fn ranking(&self, sid: &str, include_poor: bool) -> Result<Ranking, ApiError> {
        let poor = include_poor.to_string();
        self.get(
            &format!("/sessions/{}/ranking", urlenc(sid)),
            &[("include_poor", poor.as_str())],
        )
        .await
    }

    pub async fn session_posting(&self, sid: &str, pid: &str) -> Result<PostingView, ApiError> {
        self.get(
            &format!("/sessions/{}/postings/{}", urlenc(sid), urlenc(pid)),
            &[],
        )
        .await
    }

    pub async fn paste_text(
        &self,
        sid: &str,
        pid: &str,
        text: &str,
    ) -> Result<serde_json::Value, ApiError> {
        self.put(
            &format!("/sessions/{}/postings/{}/text", urlenc(sid), urlenc(pid)),
            &TextRequest { text },
        )
        .await
    }

    pub async fn ats(&self, sid: &str, pid: &str) -> Result<AtsReport, ApiError> {
        self.get(
            &format!("/sessions/{}/postings/{}/ats", urlenc(sid), urlenc(pid)),
            &[],
        )
        .await
    }

    pub async fn letter_form(&self, sid: &str, pid: &str) -> Result<LetterForm, ApiError> {
        self.get(
            &format!(
                "/sessions/{}/postings/{}/letter-form",
                urlenc(sid),
                urlenc(pid)
            ),
            &[],
        )
        .await
    }

    pub async fn write_letter(
        &self,
        sid: &str,
        pid: &str,
        fields: &std::collections::HashMap<String, String>,
    ) -> Result<LetterOut, ApiError> {
        self.post(
            &format!("/sessions/{}/postings/{}/letter", urlenc(sid), urlenc(pid)),
            &FieldsRequest { fields },
        )
        .await
    }

    pub async fn rewrite_questions(&self, sid: &str, pid: &str) -> Result<RewriteQuestions, ApiError> {
        self.get(
            &format!("/sessions/{}/postings/{}/rewrite", urlenc(sid), urlenc(pid)),
            &[],
        )
        .await
    }

    pub async fn rewrite(
        &self,
        sid: &str,
        pid: &str,
        have: &[String],
        name: &str,
    ) -> Result<RewriteResult, ApiError> {
        self.post(
            &format!("/sessions/{}/postings/{}/rewrite", urlenc(sid), urlenc(pid)),
            &RewriteRequest { have, name },
        )
        .await
    }

    pub async fn confirm_cv(&self, sid: &str, pid: &str, text: &str) -> Result<MatchInfo, ApiError> {
        self.post(
            &format!(
                "/sessions/{}/postings/{}/rewrite/confirm",
                urlenc(sid),
                urlenc(pid)
            ),
            &TextRequest { text },
        )
        .await
    }
}
