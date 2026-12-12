//! Builds the pages. Every function returns a complete HTML string.
//!
//! Rule: any text that comes from a posting or from the user is passed through
//! `esc` before it is put into the page.

use crate::api::{Posting, Preview, SearchHit, Sent};
use crate::text::{esc, urlenc};

const STYLE: &str = "\
body{font-family:system-ui,-apple-system,Segoe UI,sans-serif;max-width:60rem;margin:0 auto;padding:1rem;color:#1b1f23;background:#fafafa;line-height:1.5}\
header{border-bottom:1px solid #d0d7de;margin-bottom:1rem;padding-bottom:.5rem}\
header a{font-weight:700;font-size:1.3rem;text-decoration:none;color:#0b5cad}\
.bar{display:flex;gap:.5rem;align-items:center;flex-wrap:wrap;margin-bottom:1rem}\
.bar input[name=q]{flex:1;min-width:14rem}\
input,textarea,select,button{font:inherit;padding:.4rem .6rem;border:1px solid #bbb;border-radius:6px}\
button{background:#0b5cad;color:#fff;border-color:#0b5cad;cursor:pointer}\
button.secondary{background:#fff;color:#0b5cad}\
button.send{background:#1a7f37;border-color:#1a7f37}\
.card{display:flex;gap:1rem;background:#fff;border:1px solid #d0d7de;border-radius:8px;padding:.7rem 1rem;margin:.6rem 0}\
.card h3{margin:.1rem 0}\
.score{font-size:1.4rem;font-weight:700;min-width:4rem;color:#0b5cad}\
.badge{display:inline-block;padding:.05rem .5rem;border-radius:999px;font-size:.8rem;background:#eee}\
.badge.good{background:#dafbe1;color:#116329}\
.badge.maybe{background:#fff8c5;color:#7d4e00}\
.badge.poor{background:#ffebe9;color:#a40e26}\
.badge.applied{background:#ddf4ff;color:#0550ae}\
.muted{color:#656d76}\
.warn{color:#a40e26}\
pre{white-space:pre-wrap;background:#fff;border:1px solid #d0d7de;border-radius:8px;padding:.8rem;overflow-x:auto}\
label{display:block;margin:.6rem 0 .2rem;font-weight:600}\
form input[type=text],form input[type=email],form textarea{width:100%;box-sizing:border-box}\
.row{display:flex;gap:.6rem;margin-top:1rem;align-items:center}\
.err{background:#ffebe9;border:1px solid #ffcecb;padding:.6rem 1rem;border-radius:8px}\
";

/// What the editing form holds. It travels from page to page as hidden fields.
pub struct EditorValues {
    pub to: String,
    pub subject: String,
    pub body: String,
    pub selected: Vec<String>,
}

pub fn layout(title: &str, body: &str) -> String {
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>{}</title><style>{}</style></head>\
         <body><header><a href=\"/classic\">JobRadar</a></header><main>{}</main></body></html>",
        esc(title),
        STYLE,
        body
    )
}

fn hidden(name: &str, value: &str) -> String {
    format!(
        "<input type=\"hidden\" name=\"{}\" value=\"{}\">",
        esc(name),
        esc(value)
    )
}

fn posting_card(p: &Posting) -> String {
    let applied = if p.applied {
        "<span class=\"badge applied\">applied</span>"
    } else {
        ""
    };
    let home = if p.remote { " · home office possible" } else { "" };
    format!(
        "<article class=\"card\"><div class=\"score\">{:.0}%</div><div>\
         <h3><a href=\"/posting/{}\">{}</a></h3>\
         <p>{} · {}{}</p>\
         <p><span class=\"badge {}\">{}</span> {}</p></div></article>",
        p.score * 100.0,
        urlenc(&p.id),
        esc(&p.title),
        esc(&p.company),
        esc(&p.location),
        home,
        esc(&p.fit.verdict),
        esc(&p.fit.verdict),
        applied
    )
}

pub fn dashboard_page(
    postings: &[Posting],
    q: &str,
    include_poor: bool,
    hits: Option<&[SearchHit]>,
) -> String {
    let mut body = format!(
        "<form method=\"get\" action=\"/classic\" class=\"bar\">\
         <input name=\"q\" value=\"{}\" placeholder=\"Ask a question about the postings\">\
         <label style=\"display:inline;font-weight:400\"><input type=\"checkbox\" name=\"all\" value=\"1\"{}> show non-technical postings</label>\
         <button type=\"submit\">Search</button></form>",
        esc(q),
        if include_poor { " checked" } else { "" }
    );

    if let Some(hits) = hits {
        body.push_str("<h2>Best passages</h2>");
        if hits.is_empty() {
            body.push_str("<p class=\"muted\">No passage matches your question.</p>");
        }
        for hit in hits {
            body.push_str(&format!(
                "<article class=\"card\"><div class=\"score\">{:.2}</div><div>\
                 <h3><a href=\"/posting/{}\">{}</a></h3>\
                 <p class=\"muted\">{} · {}</p><p>{}</p></div></article>",
                hit.score,
                urlenc(&hit.id),
                esc(&hit.title),
                esc(&hit.company),
                esc(&hit.location),
                esc(&hit.passage)
            ));
        }
    }

    body.push_str(&format!("<h2>{} postings</h2>", postings.len()));
    if postings.is_empty() {
        body.push_str("<p class=\"muted\">Nothing to show. Fetch postings first (jobradar fetch) and start the API with JOBRADAR_POSTINGS and JOBRADAR_PROFILE.</p>");
    }
    for p in postings {
        body.push_str(&posting_card(p));
    }
    layout("JobRadar", &body)
}

pub fn posting_page(p: &Posting) -> String {
    let mut body = format!(
        "<h1>{}</h1><p class=\"muted\">{} · {}</p><ul>",
        esc(&p.title),
        esc(&p.company),
        esc(&p.location)
    );
    body.push_str(&format!(
        "<li>Fit: <span class=\"badge {}\">{}</span> {}</li>",
        esc(&p.fit.verdict),
        esc(&p.fit.verdict),
        esc(&p.fit.reasons.join("; "))
    ));
    body.push_str(&format!("<li>Score: {:.0}%</li>", p.score * 100.0));
    if !p.fit.onsite_city.is_empty() {
        body.push_str(&format!(
            "<li>The work is based in {}{}</li>",
            esc(&p.fit.onsite_city),
            if p.fit.mobile_possible {
                " (mobile work is mentioned)"
            } else {
                ""
            }
        ));
    }
    if let Some(hours) = p.fit.hours_max {
        body.push_str(&format!("<li>Up to {} hours per week</li>", hours));
    }
    if !p.fit.pay_hint.is_empty() {
        body.push_str(&format!("<li>Pay: {}</li>", esc(&p.fit.pay_hint)));
    }
    if p.fit.master_required {
        body.push_str("<li class=\"warn\">Asks for a master's student</li>");
    }
    if !p.matched.is_empty() {
        body.push_str(&format!("<li>You have: {}</li>", esc(&p.matched.join(", "))));
    }
    if !p.gaps.is_empty() {
        body.push_str(&format!("<li>Missing: {}</li>", esc(&p.gaps.join(", "))));
    }
    for note in &p.notes {
        body.push_str(&format!("<li class=\"muted\">{}</li>", esc(note)));
    }
    body.push_str("</ul>");

    if p.applied {
        body.push_str("<p><span class=\"badge applied\">You already applied to this posting.</span></p>");
    }
    if p.url.starts_with("http") {
        body.push_str(&format!(
            "<p><a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">Open the original posting</a></p>",
            esc(&p.url)
        ));
    }
    if p.emails.is_empty() {
        body.push_str("<p class=\"muted\">No e-mail address in the posting: it probably expects an application on its own web page.</p>");
    } else {
        body.push_str(&format!(
            "<p>Addresses found in the posting: {}</p>",
            esc(&p.emails.join(", "))
        ));
    }

    body.push_str(&format!(
        "<form method=\"post\" action=\"/posting/{}/letter\" class=\"row\">\
         <select name=\"style\"><option value=\"email\">Short e-mail</option><option value=\"letter\">Full letter</option></select>\
         <button type=\"submit\">Write it for me</button></form>",
        urlenc(&p.id)
    ));
    body.push_str(&format!(
        "<h2>Posting text</h2><pre>{}</pre>",
        esc(&p.description)
    ));
    layout(&p.title, &body)
}

pub fn editor_page(
    p: &Posting,
    v: &EditorValues,
    available: &[String],
    error: Option<&str>,
) -> String {
    let mut body = format!(
        "<h1>{}</h1><p class=\"muted\">{} · {}</p>",
        esc(&p.title),
        esc(&p.company),
        esc(&p.location)
    );
    if let Some(message) = error {
        body.push_str(&format!("<p class=\"err\">{}</p>", esc(message)));
    }
    body.push_str(&format!(
        "<form method=\"post\" action=\"/posting/{}/preview\">",
        urlenc(&p.id)
    ));
    body.push_str(&format!(
        "<label for=\"to\">To (the recipient is never guessed)</label>\
         <input id=\"to\" name=\"to\" type=\"email\" required value=\"{}\">",
        esc(&v.to)
    ));
    body.push_str(&format!(
        "<label for=\"subject\">Subject</label>\
         <input id=\"subject\" name=\"subject\" type=\"text\" required value=\"{}\">",
        esc(&v.subject)
    ));
    body.push_str(&format!(
        "<label for=\"body\">Text</label>\
         <textarea id=\"body\" name=\"body\" rows=\"20\" required>{}</textarea>",
        esc(&v.body)
    ));
    body.push_str("<label>Attachments</label>");
    if available.is_empty() {
        body.push_str("<p class=\"muted\">No files found. Put your CV and transcript in a folder and start the API with JOBRADAR_ATTACHMENTS pointing to it.</p>");
    }
    for name in available {
        let checked = if v.selected.iter().any(|s| s == name) {
            " checked"
        } else {
            ""
        };
        body.push_str(&format!(
            "<div><label style=\"display:inline;font-weight:400\">\
             <input type=\"checkbox\" name=\"attachment\" value=\"{}\"{}> {}</label></div>",
            esc(name),
            checked,
            esc(name)
        ));
    }
    body.push_str(&format!(
        "<div class=\"row\"><button type=\"submit\">Preview the e-mail</button>\
         <a href=\"/posting/{}\">Back</a></div>\
         <p class=\"muted\">Nothing is sent from this page.</p></form>",
        urlenc(&p.id)
    ));
    layout("Edit the e-mail", &body)
}

pub fn preview_page(p: &Posting, v: &EditorValues, preview: &Preview) -> String {
    let mut body = format!(
        "<h1>Review before sending</h1><p class=\"muted\">{} · {}</p>",
        esc(&p.title),
        esc(&p.company)
    );
    for warning in &preview.warnings {
        body.push_str(&format!("<p class=\"err\">{}</p>", esc(warning)));
    }
    body.push_str(&format!("<pre>{}</pre>", esc(&preview.preview)));

    body.push_str("<div class=\"row\">");
    body.push_str(&format!(
        "<form method=\"post\" action=\"/posting/{}/edit\">",
        urlenc(&p.id)
    ));
    body.push_str(&hidden("to", &v.to));
    body.push_str(&hidden("subject", &v.subject));
    body.push_str(&hidden("body", &v.body));
    for name in &v.selected {
        body.push_str(&hidden("attachment", name));
    }
    body.push_str("<button class=\"secondary\" type=\"submit\">Change something</button></form>");

    if preview.can_send {
        body.push_str(&format!(
            "<form method=\"post\" action=\"/send\">{}\
             <button class=\"send\" type=\"submit\">Ok, send this e-mail</button></form>",
            hidden("preview_id", &preview.preview_id)
        ));
    } else {
        body.push_str("<p class=\"muted\">Sending is not available for this e-mail (see the messages above).</p>");
    }
    body.push_str("</div>");
    layout("Review before sending", &body)
}

pub fn sent_page(sent: &Sent) -> String {
    let body = format!(
        "<h1>Sent</h1><p>Your application was sent to <b>{}</b>.</p>\
         <p><a href=\"/classic\">Back to the list</a></p>",
        esc(&sent.to)
    );
    layout("Sent", &body)
}

pub fn error_page(message: &str) -> String {
    let body = format!(
        "<h1>Something went wrong</h1><p class=\"err\">{}</p><p><a href=\"/classic\">Back to the list</a></p>",
        esc(message)
    );
    layout("Error", &body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Fit;

    fn sample(title: &str, id: &str) -> Posting {
        Posting {
            id: id.to_string(),
            title: title.to_string(),
            company: "Beispiel AG".to_string(),
            location: "Kassel".to_string(),
            remote: true,
            url: "https://example.com/job".to_string(),
            score: 0.57,
            matched: vec!["python".to_string()],
            gaps: vec![],
            notes: vec![],
            fit: Fit {
                verdict: "good".to_string(),
                reasons: vec!["technical content".to_string()],
                headline: title.to_string(),
                onsite_city: "Kassel".to_string(),
                mobile_possible: true,
                hours_max: Some(20),
                master_required: false,
                german_required: true,
                pay_hint: String::new(),
            },
            applied: false,
            description: "Text".to_string(),
            emails: vec![],
        }
    }

    fn values() -> EditorValues {
        EditorValues {
            to: "hr@firma.de".to_string(),
            subject: "Bewerbung".to_string(),
            body: "Hallo".to_string(),
            selected: vec!["cv.pdf".to_string()],
        }
    }

    #[test]
    fn dashboard_escapes_text_from_postings() {
        let page = dashboard_page(&[sample("<script>alert(1)</script>", "a")], "", false, None);
        assert!(!page.contains("<script>alert"));
        assert!(page.contains("&lt;script&gt;"));
    }

    #[test]
    fn links_encode_ids() {
        let page = dashboard_page(&[sample("T", "a/b")], "", false, None);
        assert!(page.contains("href=\"/posting/a%2Fb\""));
    }

    #[test]
    fn editor_escapes_the_text_area() {
        let mut v = values();
        v.body = "</textarea><script>x()</script>".to_string();
        let page = editor_page(&sample("T", "a"), &v, &[], None);
        assert!(!page.contains("<script>x()"));
        assert!(page.contains("&lt;/textarea&gt;"));
    }

    #[test]
    fn editor_shows_errors_and_checks_selected_attachments() {
        let page = editor_page(
            &sample("T", "a"),
            &values(),
            &["cv.pdf".to_string(), "grades.pdf".to_string()],
            Some("not an e-mail address"),
        );
        assert!(page.contains("not an e-mail address"));
        assert!(page.contains("value=\"cv.pdf\" checked"));
        assert!(!page.contains("value=\"grades.pdf\" checked"));
    }

    #[test]
    fn preview_offers_sending_only_when_it_is_possible() {
        let mut preview = Preview {
            preview_id: "abc123".to_string(),
            preview: "To: hr@firma.de".to_string(),
            warnings: vec![],
            can_send: true,
        };
        let page = preview_page(&sample("T", "a"), &values(), &preview);
        assert!(page.contains("action=\"/send\""));
        assert!(page.contains("name=\"preview_id\" value=\"abc123\""));

        preview.can_send = false;
        preview.warnings = vec!["You already applied to this posting.".to_string()];
        let page = preview_page(&sample("T", "a"), &values(), &preview);
        assert!(!page.contains("action=\"/send\""));
        assert!(page.contains("not available"));
        assert!(page.contains("already applied"));
    }

    #[test]
    fn preview_keeps_the_edited_values_for_going_back() {
        let preview = Preview {
            preview_id: "x".to_string(),
            preview: "p".to_string(),
            warnings: vec![],
            can_send: true,
        };
        let page = preview_page(&sample("T", "a"), &values(), &preview);
        assert!(page.contains("name=\"attachment\" value=\"cv.pdf\""));
        assert!(page.contains("name=\"subject\" value=\"Bewerbung\""));
    }
}
