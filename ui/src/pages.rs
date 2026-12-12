//! The pages of the guided flow: profile, radar, ranking, CV & ATS, letter.
//!
//! Rule (same as `html.rs`): any text that comes from a posting, from the CV or
//! from the user goes through `esc` before it is put into a page.

use crate::api::{
    AtsReport, FieldSpec, LetterForm, LetterOut, PostingView, RankRow, Ranking, SessionInfo,
};
use crate::text::{esc, urlenc};
use crate::theme::{CSS, JS};

/// Where the user is in the flow. It decides which sidebar steps are links.
pub struct Where<'a> {
    pub step: u8,
    pub sid: Option<&'a str>,
    pub pid: Option<&'a str>,
}

fn step_links(w: &Where) -> [Option<String>; 5] {
    let session = w.sid.map(|s| format!("/s/{}", urlenc(s)));
    let ranking = w.sid.map(|s| format!("/s/{}/ranking", urlenc(s)));
    let job = match (w.sid, w.pid) {
        (Some(s), Some(p)) => Some(format!("/s/{}/p/{}", urlenc(s), urlenc(p))),
        _ => None,
    };
    let letter = job.as_ref().map(|j| format!("{j}/letter"));
    [Some("/".to_string()), session, ranking, job, letter]
}

fn sidebar(w: &Where) -> String {
    const NAMES: [&str; 5] = ["Profile", "Radar", "Ranking", "CV and ATS", "Cover letter"];
    let links = step_links(w);
    let mut items = String::new();
    for (i, name) in NAMES.iter().enumerate() {
        let n = (i + 1) as u8;
        let class = if n == w.step {
            "step on"
        } else if n < w.step {
            "step done"
        } else {
            "step"
        };
        let mark = if n < w.step { "&#10003;".to_string() } else { n.to_string() };
        match &links[i] {
            Some(href) => items.push_str(&format!(
                "<li><a class=\"{class}\" href=\"{href}\"><b>{mark}</b><span>{name}</span></a></li>"
            )),
            None => items.push_str(&format!(
                "<li><span class=\"step off\"><b>{n}</b><span>{name}</span></span></li>"
            )),
        }
    }
    format!(
        "<aside class=\"side\"><div class=\"logo\"><i></i>JobRadar</div>\
         <a class=\"new\" href=\"/\">+ New search</a>\
         <nav aria-label=\"Steps\"><ol class=\"steps\">{items}</ol></nav>\
         <div class=\"privacy\">Your CV stays on this computer. Only short search words go to the job board. \
         Nothing is sent to an employer.</div></aside>"
    )
}

pub fn shell(w: &Where, title: &str, body: &str) -> String {
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>{} - JobRadar</title><style>{}</style></head><body>\
         <div class=\"app\">{}<main class=\"main\">{}</main></div>\
         <div class=\"overlay\" id=\"overlay\" role=\"status\"><div><div class=\"radar\"></div>\
         <p id=\"overlay-text\">Working...</p></div></div>\
         <script>{}</script></body></html>",
        esc(title),
        CSS,
        sidebar(w),
        body,
        JS
    )
}

fn chips(items: &[String], class: &str) -> String {
    if items.is_empty() {
        return String::new();
    }
    let inner: String = items
        .iter()
        .map(|i| format!("<span class=\"chip {class}\">{}</span>", esc(i)))
        .collect();
    format!("<div class=\"chips\">{inner}</div>")
}

fn error_box(message: Option<&str>) -> String {
    match message {
        Some(m) => format!("<div class=\"err\" role=\"alert\">{}</div>", esc(m)),
        None => String::new(),
    }
}

fn ring(percent: u32, big: bool) -> String {
    let tone = if percent >= 65 {
        ""
    } else if percent >= 40 {
        " mid"
    } else {
        " low"
    };
    let size = if big { " big" } else { "" };
    format!(
        "<div class=\"ring{tone}{size}\" style=\"--p:{percent}\" role=\"img\" aria-label=\"{percent} percent\"><b>{percent}</b></div>"
    )
}

fn verdict_badge(verdict: &str) -> String {
    let (class, label) = match verdict {
        "good" => ("good", "good fit"),
        "maybe" => ("maybe", "check details"),
        "poor" => ("poor", "weak fit"),
        _ => return String::new(),
    };
    format!("<span class=\"badge {class}\">{label}</span>")
}

// ---- 1. profile ------------------------------------------------------------

pub fn onboarding_page(cv: &str, description: &str, error: Option<&str>) -> String {
    let w = Where { step: 1, sid: None, pid: None };
    let examples = [
        "Working student in AI / LLM, 20 hours a week, near Kassel, Python and RAG.",
        "Internship in data engineering, remote is fine, Python and SQL.",
        "Junior software developer, full time, Berlin or remote.",
    ];
    let example_chips: String = examples
        .iter()
        .map(|e| {
            format!(
                "<button type=\"button\" class=\"chip\" data-fill=\"{}\" data-into=\"description\">{}</button>",
                esc(e),
                esc(e)
            )
        })
        .collect();
    let body = format!(
        "<div class=\"eyebrow\">Step 1 &middot; Your profile</div>\
         <h1><span class=\"grad\">Tell JobRadar who you are</span><br>and what you want.</h1>\
         <p class=\"lead\">Two things only: your CV and a few lines about your needs. \
         JobRadar searches the job board from your words, then ranks what it finds.</p>{}\
         <form method=\"post\" action=\"/start\" data-busy=\"Scanning the job board...\">\
         <div class=\"grid2\">\
         <section class=\"card\"><label for=\"cvtext\">1. Your CV</label>\
         <label class=\"drop\" id=\"drop\" for=\"cvfile\"><input type=\"file\" id=\"cvfile\" accept=\".pdf,.txt,.md\">\
         <strong>Drop your CV here or click to choose</strong><span class=\"hint\">PDF, TXT or MD, up to 5 MB</span></label>\
         <div class=\"status\" id=\"cvstatus\" aria-live=\"polite\"></div>\
         <textarea id=\"cvtext\" name=\"cv_text\" rows=\"9\" placeholder=\"...or paste the text of your CV\" required>{}</textarea></section>\
         <section class=\"card\"><label for=\"description\">2. Your profile, needs and expectations</label>\
         <textarea id=\"description\" name=\"description\" rows=\"11\" required \
         placeholder=\"What are you studying? What do you want to do? Where, how many hours, remote or on site, what matters to you?\">{}</textarea>\
         <div class=\"hint\" style=\"margin:10px 0 4px\">Examples, click to try:</div><div class=\"chips\">{}</div></section>\
         </div><div class=\"row\" style=\"margin-top:22px\"><button class=\"btn\" type=\"submit\">Launch the radar &rarr;</button>\
         <span class=\"hint\">You can review and edit the CV text before you launch.</span></div></form>",
        error_box(error),
        esc(cv),
        esc(description),
        example_chips
    );
    shell(&w, "Profile", &body)
}

// ---- 2. radar ------------------------------------------------------------

pub fn radar_page(info: &SessionInfo) -> String {
    let w = Where { step: 2, sid: Some(info.id.as_str()), pid: None };
    let sid = urlenc(&info.id);
    let u = &info.understood;
    let mut understood: Vec<String> = Vec::new();
    if !u.kind.is_empty() {
        understood.push(u.kind.clone());
    }
    if !u.place.is_empty() {
        understood.push(format!("near {}", u.place));
    }
    if u.hours > 0 {
        understood.push(format!("{} h/week", u.hours));
    }
    understood.push(if u.remote_ok { "remote ok".to_string() } else { "on site".to_string() });

    let source = if info.source == "live" {
        "<span class=\"badge live\">live job board</span>"
    } else {
        "<span class=\"badge maybe\">local examples</span>"
    };
    let notice = if info.notice.is_empty() {
        String::new()
    } else {
        format!("<div class=\"notice\">{}</div>", esc(&info.notice))
    };

    let mut body = format!(
        "<div class=\"eyebrow\">Step 2 &middot; Radar</div>\
         <h1><span class=\"grad\">{} postings</span> on the radar</h1>\
         <div class=\"row\">{}<span class=\"hint\">searched for: {}</span></div>{}\
         <h2>What I understood from you</h2>{}{}",
        info.count,
        source,
        esc(&info.queries.join(" / ")),
        notice,
        chips(&understood, ""),
        if u.skills.is_empty() {
            "<p class=\"hint\">No technical skill was recognised. Add tool names to your description for better results.</p>"
                .to_string()
        } else {
            format!("<p class=\"hint\">Skills found in your CV and text:</p>{}", chips(&u.skills, "ok"))
        }
    );

    if info.count > 0 {
        body.push_str(&format!(
            "<section class=\"card ask\"><div><h2>Check how well they match your profile?</h2>\
             <p>I compare each posting with your CV and your wishes, then rank them from most to least compatible.</p></div>\
             <div class=\"row\"><a class=\"btn\" href=\"/s/{sid}/ranking\">Yes, rank them &rarr;</a>\
             <a class=\"btn ghost\" href=\"#all\">Just show the list</a></div></section>\
             <h2 id=\"all\">All postings found</h2><div class=\"list\">"
        ));
        for (i, p) in info.postings.iter().enumerate() {
            let home = if p.remote { " &middot; home office possible" } else { "" };
            body.push_str(&format!(
                "<a class=\"card job\" style=\"--i:{}\" href=\"/s/{}/p/{}\"><div class=\"body\"><h3>{}</h3>\
                 <div class=\"meta\">{} &middot; {}{}</div></div><span class=\"hint\">open &rarr;</span></a>",
                i.min(12),
                sid,
                urlenc(&p.id),
                esc(&p.title),
                esc(&p.company),
                esc(&p.location),
                home
            ));
        }
        body.push_str("</div>");
    } else {
        body.push_str(
            "<section class=\"card\"><h2 style=\"margin-top:0\">Nothing found</h2>\
             <p>Try again with other words: a job title, a tool, a city.</p>\
             <a class=\"btn\" href=\"/\">Change my description</a></section>",
        );
    }
    shell(&w, "Radar", &body)
}

// ---- 3. ranking ------------------------------------------------------------

fn rank_card(sid: &str, row: &RankRow, index: usize) -> String {
    let home = if row.remote { " &middot; home office possible" } else { "" };
    let saved = if row.has_text {
        "<span class=\"chip ok\">description saved</span>"
    } else {
        ""
    };
    let reasons: Vec<String> = row.reasons.iter().chain(row.notes.iter()).cloned().collect();
    format!(
        "<article class=\"card job\" style=\"--i:{}\">{}<div class=\"body\">\
         <div class=\"row\"><h3>{}</h3>{}{}</div>\
         <div class=\"meta\">{} &middot; {}{}</div>{}{}{}</div>\
         <a class=\"btn small\" href=\"/s/{}/p/{}\">Improve my CV &rarr;</a></article>",
        index.min(14),
        ring(row.percent, false),
        esc(&row.title),
        verdict_badge(&row.verdict),
        saved,
        esc(&row.company),
        esc(&row.location),
        home,
        chips(&row.matched, "ok"),
        chips(&row.gaps, "gap"),
        if reasons.is_empty() {
            String::new()
        } else {
            format!("<div class=\"hint\">{}</div>", esc(&reasons.join(" | ")))
        },
        urlenc(sid),
        urlenc(&row.id)
    )
}

pub fn ranking_page(sid: &str, ranking: &Ranking, all: bool) -> String {
    let w = Where { step: 3, sid: Some(sid), pid: None };
    let mut body = format!(
        "<div class=\"eyebrow\">Step 3 &middot; Ranking</div>\
         <h1>From <span class=\"grad\">most to least compatible</span></h1>\
         <p class=\"lead\">The score mixes the skills a posting asks for (the ones you have are green, the missing ones dashed) \
         with how close its text is to your CV and wishes. It is a guide, not a verdict.</p>"
    );
    if ranking.hidden > 0 && !all {
        body.push_str(&format!(
            "<p class=\"hint\">{} posting(s) are hidden because they look unrelated to a technical role. \
             <a href=\"/s/{}/ranking?all=1\">Show them</a></p>",
            ranking.hidden,
            urlenc(sid)
        ));
    } else if all {
        body.push_str(&format!(
            "<p class=\"hint\"><a href=\"/s/{}/ranking\">Hide weak fits</a></p>",
            urlenc(sid)
        ));
    }
    if ranking.rows.is_empty() {
        body.push_str("<section class=\"card\">No posting to rank.</section>");
    } else {
        body.push_str("<div class=\"list\">");
        for (i, row) in ranking.rows.iter().enumerate() {
            body.push_str(&rank_card(sid, row, i));
        }
        body.push_str("</div>");
    }
    body.push_str(
        "<p class=\"hint\" style=\"margin-top:24px\">Next: pick a posting, paste its description, and JobRadar \
         shows how to adapt your CV so that an applicant-tracking system reads it well.</p>",
    );
    shell(&w, "Ranking", &body)
}

// ---- 4. CV and ATS -------------------------------------------------------

pub fn job_page(sid: &str, p: &PostingView, error: Option<&str>) -> String {
    let w = Where { step: 4, sid: Some(sid), pid: Some(p.id.as_str()) };
    let base = format!("/s/{}/p/{}", urlenc(sid), urlenc(&p.id));
    let link = if p.url.is_empty() {
        String::new()
    } else {
        format!(
            "<a class=\"btn ghost small\" href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">Open the posting &#8599;</a>",
            esc(&p.url)
        )
    };
    let saved = if p.has_text {
        format!(
            "<div class=\"notice\" style=\"border-color:rgba(52,211,153,.4);background:rgba(52,211,153,.08);color:#a7f3d0\">\
             Description saved. <a href=\"{base}/cv\">See the CV analysis</a> or <a href=\"{base}/letter\">write the letter</a>. \
             Paste again below to replace it.</div>"
        )
    } else {
        String::new()
    };
    let body = format!(
        "<div class=\"eyebrow\">Step 4 &middot; CV and ATS</div><h1>{}</h1>\
         <div class=\"row\"><span class=\"hint\">{} &middot; {}</span>{}{}</div>{}{}\
         <section class=\"card\" style=\"margin-top:22px\"><h2 style=\"margin-top:0\">Give JobRadar the full text of the posting</h2>\
         <ol class=\"steps-help\"><li>Open the posting with the button above.</li>\
         <li>Select the whole description and copy it.</li><li>Paste it here. JobRadar then compares it with your CV.</li></ol>\
         <form method=\"post\" action=\"{base}/text\" data-busy=\"Comparing your CV with the posting...\">\
         <label for=\"posting_text\" class=\"lab\">Posting description</label>\
         <textarea id=\"posting_text\" name=\"text\" rows=\"12\" required placeholder=\"Paste the posting here\"></textarea>\
         <div class=\"row\" style=\"margin-top:16px\"><button class=\"btn\" type=\"submit\">Analyse my CV for this posting &rarr;</button></div></form></section>",
        esc(&p.title),
        esc(&p.company),
        esc(&p.location),
        verdict_badge(&p.verdict),
        link,
        error_box(error),
        saved
    );
    shell(&w, &p.title, &body)
}

fn check_list(report: &AtsReport) -> String {
    let mut out = String::from("<ul class=\"checks\">");
    for c in &report.checks {
        let (class, mark) = if c.ok { ("y", "&#10003;") } else { ("n", "&#10007;") };
        let tip = if c.tip.is_empty() {
            String::new()
        } else {
            format!("<div class=\"hint\">{}</div>", esc(&c.tip))
        };
        out.push_str(&format!(
            "<li><span class=\"{class}\">{mark}</span><div>{}{}</div></li>",
            esc(&c.label),
            tip
        ));
    }
    out.push_str("</ul>");
    out
}

pub fn ats_page(sid: &str, pid: &str, title: &str, r: &AtsReport) -> String {
    let w = Where { step: 4, sid: Some(sid), pid: Some(pid) };
    let base = format!("/s/{}/p/{}", urlenc(sid), urlenc(pid));
    let tips: String = r.tips.iter().map(|t| format!("<li>{}</li>", esc(t))).collect();
    let summary = if r.summary_suggestion.is_empty() {
        String::new()
    } else {
        format!(
            "<section class=\"card\"><h2 style=\"margin-top:0\">A summary line you can adapt</h2>\
             <p class=\"hint\">Built only from skills already on your CV. Rewrite it in your own words.</p>\
             <pre class=\"mono\" id=\"summary\">{}</pre>\
             <button type=\"button\" class=\"btn ghost small\" data-copy=\"summary\">Copy</button></section>",
            esc(&r.summary_suggestion)
        )
    };
    let body = format!(
        "<div class=\"eyebrow\">Step 4 &middot; CV and ATS</div><h1>Your CV against <span class=\"grad\">{}</span></h1>\
         <div class=\"grid2\" style=\"margin-top:20px\">\
         <section class=\"card row\">{}<div><h2 style=\"margin:0\">Keyword match</h2>\
         <p class=\"hint\" style=\"margin:4px 0 0\">Share of the posting's important words that your CV already contains.</p></div></section>\
         <section class=\"card\"><h2 style=\"margin-top:0\">Ready to read?</h2>{}</section></div>\
         <section class=\"card\" style=\"margin-top:18px\"><h2 style=\"margin-top:0\">Words</h2>\
         <div class=\"lab\">Already on your CV</div>{}\
         <div class=\"lab\">You said you have these, but the CV does not show them: add them</div>{}\
         <div class=\"lab\">Asked by the posting, not on your CV or in your profile</div>{}\
         <div class=\"lab\">Other words the posting repeats</div>{}</section>\
         <section class=\"card\" style=\"margin:18px 0\"><h2 style=\"margin-top:0\">What to change</h2><ul>{}</ul></section>{}\
         <div class=\"row\" style=\"margin-top:22px\"><a class=\"btn\" href=\"{base}/letter\">Write the cover letter &rarr;</a>\
         <a class=\"btn ghost\" href=\"{base}\">Paste another description</a></div>",
        esc(title),
        ring(r.score, true),
        check_list(r),
        chips(&r.found, "ok"),
        chips(&r.add_to_cv, "warn"),
        chips(&r.gaps, "gap"),
        chips(&r.missing_other, "gap"),
        tips,
        summary
    );
    shell(&w, "CV and ATS", &body)
}

// ---- 5. letter -------------------------------------------------------------

fn field_html(f: &FieldSpec) -> String {
    let required = if f.required { " required" } else { "" };
    let star = if f.required { " *" } else { "" };
    let control = if f.kind == "area" {
        format!(
            "<textarea id=\"f_{k}\" name=\"{k}\" rows=\"4\"{required}>{v}</textarea>",
            k = esc(&f.key),
            v = esc(&f.value)
        )
    } else {
        format!(
            "<input type=\"text\" id=\"f_{k}\" name=\"{k}\" value=\"{v}\"{required}>",
            k = esc(&f.key),
            v = esc(&f.value)
        )
    };
    format!(
        "<div class=\"field\"><label for=\"f_{}\">{}{}</label><div class=\"hint\" style=\"margin:-4px 0 6px\">{}</div>{}</div>",
        esc(&f.key),
        esc(&f.label),
        star,
        esc(&f.hint),
        control
    )
}

pub fn letter_page(sid: &str, pid: &str, form: &LetterForm, out: Option<&LetterOut>) -> String {
    let w = Where { step: 5, sid: Some(sid), pid: Some(pid) };
    let base = format!("/s/{}/p/{}", urlenc(sid), urlenc(pid));
    let fields: &[FieldSpec] = match out {
        Some(o) => o.fields.as_slice(),
        None => form.fields.as_slice(),
    };
    let inputs: String = fields.iter().map(field_html).collect();
    let result = match out {
        None => "<section class=\"card\"><h2 style=\"margin-top:0\">Your letter appears here</h2>\
                 <p class=\"hint\">Fill in the fields and press the button. JobRadar writes only the frame: \
                 every claim about you comes from your own words.</p></section>"
            .to_string(),
        Some(o) => {
            let missing = if o.missing.is_empty() {
                String::new()
            } else {
                format!(
                    "<div class=\"notice\">Still empty: {}. The letter is shorter without them.</div>",
                    esc(&o.missing.join(", "))
                )
            };
            format!(
                "{}<section class=\"card\"><div class=\"lab\">Subject</div><div class=\"mono\" id=\"subject\" style=\"padding:10px 14px\">{}</div>\
                 <div class=\"lab\" style=\"margin-top:14px\">Letter</div><pre class=\"letter\" id=\"letter\">{}</pre>\
                 <div class=\"row\"><button type=\"button\" class=\"btn small\" data-copy=\"letter\">Copy the letter</button>\
                 <button type=\"button\" class=\"btn ghost small\" data-download=\"letter\" data-name=\"cover-letter.txt\">Download .txt</button></div>\
                 <p class=\"hint\">JobRadar does not send anything. Copy the letter into your own e-mail or application form.</p></section>",
                missing,
                esc(&o.subject),
                esc(&o.body)
            )
        }
    };
    let body = format!(
        "<div class=\"eyebrow\">Step 5 &middot; Cover letter</div>\
         <h1>A letter for <span class=\"grad\">{}</span></h1>\
         <div class=\"grid2\" style=\"margin-top:20px\"><form method=\"post\" action=\"{base}/letter\" class=\"card\">{}\
         <div class=\"row\"><button class=\"btn\" type=\"submit\">Write my letter &rarr;</button>\
         <a class=\"btn ghost\" href=\"{base}/cv\">&larr; CV analysis</a></div></form><div>{}</div></div>",
        esc(&form.posting.title),
        inputs,
        result
    );
    shell(&w, "Cover letter", &body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{Check, PostingRef};

    fn row(title: &str) -> RankRow {
        RankRow {
            id: "ba-1/2".into(),
            title: title.into(),
            company: "ACME".into(),
            location: "Kassel".into(),
            remote: true,
            url: String::new(),
            percent: 72,
            matched: vec!["python".into()],
            gaps: vec!["docker".into()],
            notes: vec![],
            verdict: "good".into(),
            reasons: vec![],
            has_text: false,
        }
    }

    #[test]
    fn onboarding_escapes_what_the_user_typed() {
        let page = onboarding_page("</textarea><script>alert(1)</script>", "<b>x</b>", Some("bad <i>"));
        assert!(!page.contains("</textarea><script>alert(1)"));
        assert!(page.contains("&lt;/textarea&gt;&lt;script&gt;"));
        assert!(page.contains("&lt;b&gt;x&lt;/b&gt;"));
        assert!(page.contains("bad &lt;i&gt;"));
    }

    #[test]
    fn sidebar_links_only_reachable_steps() {
        let first = onboarding_page("", "", None);
        assert!(first.contains("step off"));
        assert!(!first.contains("/s/"));
        let ranking = ranking_page("abc", &Ranking { count: 1, hidden: 0, notice: String::new(), rows: vec![] }, false);
        assert!(ranking.contains("href=\"/s/abc\""));
        assert!(ranking.contains("href=\"/s/abc/ranking\""));
        assert!(ranking.contains("step on"));
    }

    #[test]
    fn ranking_escapes_titles_and_encodes_ids() {
        let ranking = Ranking { count: 1, hidden: 2, notice: String::new(), rows: vec![row("<img src=x>")] };
        let page = ranking_page("abc", &ranking, false);
        assert!(!page.contains("<img src=x>"));
        assert!(page.contains("&lt;img src=x&gt;"));
        assert!(page.contains("/s/abc/p/ba-1%2F2"));
        assert!(page.contains("--p:72"));
        assert!(page.contains("ranking?all=1"));
    }

    #[test]
    fn ats_page_lists_checks_and_escapes_text() {
        let report = AtsReport {
            score: 40,
            found: vec!["python".into()],
            missing_tech: vec![],
            add_to_cv: vec!["sql".into()],
            gaps: vec!["<kubernetes>".into()],
            missing_other: vec![],
            checks: vec![
                Check { label: "E-mail address".into(), ok: false, tip: "Add it".into() },
                Check { label: "Phone".into(), ok: true, tip: String::new() },
            ],
            tips: vec!["Do <this>".into()],
            summary_suggestion: String::new(),
        };
        let page = ats_page("s1", "p1", "Job", &report);
        assert!(page.contains("&lt;kubernetes&gt;"));
        assert!(page.contains("Do &lt;this&gt;"));
        assert!(page.contains("&#10007;"));
        assert!(page.contains("/s/s1/p/p1/letter"));
    }

    #[test]
    fn letter_page_shows_missing_fields_and_escapes_the_body() {
        let spec = |key: &str, value: &str| FieldSpec {
            key: key.into(),
            label: "Label".into(),
            kind: "area".into(),
            hint: String::new(),
            required: true,
            value: value.into(),
        };
        let pr = || PostingRef { id: "p".into(), title: "Job".into(), company: "ACME".into() };
        let form = LetterForm { posting: pr(), fields: vec![spec("motivation", "")] };
        let out = LetterOut {
            subject: "Bewerbung".into(),
            body: "Hallo <script>".into(),
            missing: vec!["Motivation".into()],
            posting: pr(),
            fields: vec![spec("motivation", "a\"b")],
        };
        let page = letter_page("s", "p", &form, Some(&out));
        assert!(page.contains("Still empty: Motivation"));
        assert!(page.contains("Hallo &lt;script&gt;"));
        assert!(page.contains("a&quot;b"));
        assert!(!letter_page("s", "p", &form, None).contains("Still empty"));
    }
}
