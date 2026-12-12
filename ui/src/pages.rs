//! The pages of the guided flow: profile, radar, ranking, CV & ATS, letter.
//!
//! Rules: (1) any text that comes from a posting, from the CV or from the user
//! goes through `esc` before it is put into a page; (2) every sentence the
//! interface itself says comes from `i18n::t`, so it exists in three languages.

use crate::api::{
    AtsReport, FieldSpec, LetterForm, LetterOut, MatchInfo, PostingView, RankRow, Ranking, RewriteQuestions,
    RewriteResult, SessionInfo,
};
use crate::i18n::{fill, t, Lang, Ui, COUNTRIES};
use crate::text::{esc, urlenc};
use crate::theme::{CSS, JS};

/// Where the user is in the flow. It decides which sidebar entries are links.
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
    [Some("/start".to_string()), session, ranking, job, letter]
}

fn location_box(ui: &Ui) -> String {
    let l = ui.lang;
    let options: String = COUNTRIES
        .iter()
        .map(|(code, name, _)| {
            let selected = if *code == ui.country { " selected" } else { "" };
            format!("<option value=\"{code}\"{selected}>{}</option>", esc(name))
        })
        .collect();
    let blank = if ui.country.is_empty() { " selected" } else { "" };
    let links: String = [("en", "EN"), ("fr", "FR"), ("de", "DE")]
        .iter()
        .map(|(code, label)| {
            let on = if Lang::from_code(code) == Some(l) { " class=\"on\" aria-current=\"true\"" } else { "" };
            format!("<a href=\"/lang?lang={code}\"{on}>{label}</a>")
        })
        .collect();
    format!(
        "<form class=\"loc\" method=\"get\" action=\"/lang\">\
         <label for=\"country\">{}</label>\
         <select id=\"country\" name=\"country\" data-submit=\"1\"><option value=\"\" disabled{blank}>-</option>{options}</select>\
         <noscript><button class=\"btn small\" type=\"submit\">OK</button></noscript>\
         <span class=\"hint\" style=\"color:#94a3b8\">{}</span><div class=\"langs\">{links}</div></form>",
        t(l, "country"),
        t(l, "language")
    )
}

fn header(ui: &Ui, w: &Where) -> String {
    let l = ui.lang;
    const KEYS: [&str; 5] = ["nav_profile", "nav_radar", "nav_ranking", "nav_cv", "nav_letter"];
    let links = step_links(w);
    let mut items = String::new();
    for (i, key) in KEYS.iter().enumerate() {
        let n = (i + 1) as u8;
        let name = t(l, key);
        match &links[i] {
            Some(href) if n == w.step => items.push_str(&format!(
                "<li><a class=\"on\" href=\"{href}\" aria-current=\"page\">{name}</a></li>"
            )),
            Some(href) => items.push_str(&format!("<li><a href=\"{href}\">{name}</a></li>")),
            None => items.push_str(&format!("<li><span class=\"off\">{name}</span></li>")),
        }
    }
    let button = if w.step == 0 { "lp_cta" } else { "new_search" };
    format!(
        "<header class=\"top\"><div class=\"wrap bar\"><a class=\"brand\" href=\"/\">Job<span>Radar</span></a>\
         <nav class=\"nav\" aria-label=\"Steps\"><ul>{items}</ul></nav>\
         <div class=\"actions\"><a class=\"btn small\" href=\"/start\">{}</a>\
         <button type=\"button\" class=\"theme\" id=\"theme-toggle\" aria-label=\"{}\" title=\"{}\">\
         <svg class=\"moon\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z\"/></svg>\
         <svg class=\"sun\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"4\"/>\
         <path d=\"M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4\"/></svg>\
         </button></div></div></header>",
        t(l, button),
        t(l, "theme"),
        t(l, "theme")
    )
}

fn footer(ui: &Ui) -> String {
    let l = ui.lang;
    format!(
        "<footer class=\"foot\"><div class=\"wrap\"><div class=\"cols\"><div>\
         <a class=\"brand\" href=\"/\">Job<span>Radar</span></a>\
         <div class=\"privacy\">{}</div>{}</div>\
         <div><h4>{}</h4><a href=\"/start\">{}</a><a href=\"/start\">{}</a><a href=\"/start\">{}</a><a href=\"/start\">{}</a></div>\
         <div><h4>{}</h4><a href=\"https://portfolio.naguepc.de\" target=\"_blank\" rel=\"noopener noreferrer\">{} MrNague</a>\
         <span>JustCode-KL</span></div></div>\
         <div class=\"copy\">&copy; 2026 JobRadar</div></div></footer>",
        t(l, "privacy"),
        location_box(ui),
        t(l, "lp_tools"),
        t(l, "nav_profile"),
        t(l, "nav_ranking"),
        t(l, "nav_cv"),
        t(l, "nav_letter"),
        t(l, "ft_project"),
        t(l, "ft_built")
    )
}

fn page(ui: &Ui, w: &Where, title: &str, inner: &str) -> String {
    format!(
        "<!doctype html><html lang=\"{}\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>{} - JobRadar</title><style>{}</style>\
         <script>try{{if(localStorage.getItem('jr-theme')==='dark'){{document.documentElement.setAttribute('data-theme','dark');}}}}catch(e){{}}</script>\
         </head><body>{}{}{}\
         <div class=\"overlay\" id=\"overlay\" role=\"status\"><div><div class=\"spin\"></div>\
         <p id=\"overlay-text\"></p></div></div><script>{}</script></body></html>",
        ui.lang.code(),
        esc(title),
        CSS,
        header(ui, w),
        inner,
        footer(ui),
        JS
    )
}

/// A flow page: the content sits in a centred container.
pub fn shell(ui: &Ui, w: &Where, title: &str, body: &str) -> String {
    page(ui, w, title, &format!("<main class=\"main\"><div class=\"wrap\">{}</div></main>", body))
}

// ---- landing page ----------------------------------------------------------

fn sample_row(l: Lang, name: &str, company: &str, place: &str, percent: u32) -> String {
    format!(
        "<div class=\"it\"><div><strong>{}</strong><span class=\"s\">{} &middot; {}</span></div>{}</div>",
        esc(name),
        esc(company),
        esc(place),
        stars(l, percent, false)
    )
}

pub fn landing_page(ui: &Ui) -> String {
    let l = ui.lang;
    let w = Where { step: 0, sid: None, pid: None };
    let rows = format!(
        "{}{}",
        sample_row(l, "Working Student AI Engineer", "MrNague", "Remote", 92),
        sample_row(l, "Werkstudent Software Development", "JustCode-KL", "Kaiserslautern", 81)
    );
    let paper = "<div class=\"paper\"><i></i><i></i><i></i><i></i><i></i><i></i></div>";
    let inner = format!(
        "<main><section class=\"hero\"><div class=\"wrap\"><h1>{}<br><em>{}</em></h1><p>{}</p>\
         <a class=\"btn big\" href=\"/start\">{} &rarr;</a></div></section>\
         <section class=\"band\"><div class=\"wrap\"><h2 class=\"title\">{}</h2>\
         <div class=\"tools\"><div class=\"tool blue\"><h3>{}</h3><p>{}</p><a class=\"go\" href=\"/start\">{} &rarr;</a>\
         <div class=\"papers\" aria-hidden=\"true\">{paper}{paper}{paper}</div><span class=\"pill\"><b>&#9733;</b> ATS</span></div>\
         <div class=\"tool\"><h3>{}</h3><p>{}</p><a class=\"go\" href=\"/start\">{} &rarr;</a>\
         <div class=\"papers\" aria-hidden=\"true\">{paper}{paper}</div></div></div>\
         <div class=\"tools second\"><div class=\"tool\"><h3>{}</h3><p>{}</p><a class=\"go\" href=\"/start\">{} &rarr;</a></div>\
         <div class=\"tool black\"><h3>{}</h3><p>{}</p><a class=\"go\" href=\"/start\">{} &rarr;</a>\
         <div class=\"mini\">{}</div><div class=\"tag\">{}</div></div></div></div></section>\
         <section class=\"wrap\" style=\"padding-top:64px\"><h2 class=\"title\" style=\"text-align:center;font-size:2rem;font-weight:600;margin:0 0 32px\">{}</h2>\
         <div class=\"steps4\">{}</div>\
         <div class=\"cta\"><div><h2>{}</h2><p>{}</p></div><a class=\"btn light big\" href=\"/start\">{} &rarr;</a></div><div class=\"after-cta\"></div></section></main>",
        t(l, "lp_h1a"),
        t(l, "lp_h1b"),
        t(l, "lp_sub"),
        t(l, "lp_cta"),
        t(l, "lp_tools"),
        t(l, "lp_t1"),
        t(l, "lp_t1p"),
        t(l, "lp_t1l"),
        t(l, "nav_letter"),
        t(l, "lp_t2p"),
        t(l, "lp_t2l"),
        t(l, "lp_jobs"),
        t(l, "lp_jobsp"),
        t(l, "ob_go"),
        t(l, "nav_ranking"),
        t(l, "lp_rankp"),
        t(l, "lp_rankl"),
        rows,
        t(l, "lp_example"),
        t(l, "lp_how"),
        step_cards(l),
        t(l, "lp_banner"),
        t(l, "lp_bannerp"),
        t(l, "lp_cta")
    );
    page(ui, &w, "JobRadar", &inner)
}

fn step_cards(l: Lang) -> String {
    [("lp_s1", "lp_s1p"), ("lp_s2", "lp_s2p"), ("lp_s3", "lp_s3p"), ("lp_s4", "lp_s4p")]
        .iter()
        .enumerate()
        .map(|(i, (title, text))| {
            format!(
                "<div class=\"card\"><b>{}</b><h3>{}</h3><p class=\"hint\" style=\"margin:6px 0 0\">{}</p></div>",
                i + 1,
                t(l, title),
                t(l, text)
            )
        })
        .collect()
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

/// Five stars, filled in proportion to the percentage (100 % = 5 stars).
fn stars(l: Lang, percent: u32, big: bool) -> String {
    let value = format!("{:.1}", percent.min(100) as f64 / 20.0);
    let size = if big { " big" } else { "" };
    format!(
        "<span class=\"stars{size}\" style=\"--s:{value}\" role=\"img\" aria-label=\"{}\">&#9733;&#9733;&#9733;&#9733;&#9733;</span>",
        esc(&fill(t(l, "stars"), &value))
    )
}

fn verdict_badge(l: Lang, verdict: &str) -> String {
    let (class, key) = match verdict {
        "good" => ("good", "v_good"),
        "maybe" => ("maybe", "v_maybe"),
        "poor" => ("poor", "v_poor"),
        _ => return String::new(),
    };
    format!("<span class=\"badge {class}\">{}</span>", t(l, key))
}

fn eyebrow(l: Lang, step: u8, name_key: &str) -> String {
    format!(
        "<div class=\"eyebrow\">{} &middot; {}</div>",
        fill(t(l, "step"), &step.to_string()),
        t(l, name_key)
    )
}

// ---- 1. profile ------------------------------------------------------------

pub fn onboarding_page(ui: &Ui, cv: &str, description: &str, error: Option<&str>) -> String {
    let l = ui.lang;
    let w = Where { step: 1, sid: None, pid: None };
    let example_chips: String = ["ob_ex1", "ob_ex2", "ob_ex3"]
        .iter()
        .map(|k| {
            format!(
                "<button type=\"button\" class=\"chip\" data-fill=\"{}\" data-into=\"description\">{}</button>",
                esc(t(l, k)),
                esc(t(l, k))
            )
        })
        .collect();
    let body = format!(
        "<div class=\"col\"><h1>{}</h1><p class=\"lead\">{}</p>{}\
         <form method=\"post\" action=\"/start\" data-busy=\"{}\">\
         <section class=\"card\"><label for=\"cvtext\">{}</label>\
         <label class=\"drop\" id=\"drop\" for=\"cvfile\" data-m-reading=\"{}\" data-m-done=\"{}\" data-m-big=\"{}\" data-m-net=\"{}\">\
         <input type=\"file\" id=\"cvfile\" accept=\".pdf,.txt,.md\"><strong>{}</strong><span class=\"hint\">{}</span></label>\
         <div class=\"status\" id=\"cvstatus\" aria-live=\"polite\"></div>\
         <textarea id=\"cvtext\" name=\"cv_text\" rows=\"7\" placeholder=\"{}\" required>{}</textarea></section>\
         <section class=\"card\"><label for=\"description\">{}</label>\
         <textarea id=\"description\" name=\"description\" rows=\"6\" placeholder=\"{}\" required>{}</textarea>\
         <div class=\"hint\" style=\"margin-top:8px\">{}</div><div class=\"chips\">{}</div></section>\
         <div class=\"row\"><button class=\"btn\" type=\"submit\">{}</button><span class=\"hint\">{}</span></div></form></div>",
        t(l, "ob_title"),
        t(l, "ob_lead"),
        error_box(error),
        esc(t(l, "ob_busy")),
        t(l, "ob_cv"),
        esc(t(l, "js_reading")),
        esc(t(l, "js_done")),
        esc(t(l, "js_big")),
        esc(t(l, "js_net")),
        t(l, "ob_drop"),
        t(l, "ob_drop_hint"),
        esc(t(l, "ob_paste")),
        esc(cv),
        t(l, "ob_desc"),
        esc(t(l, "ob_desc_ph")),
        esc(description),
        t(l, "ob_examples"),
        example_chips,
        t(l, "ob_go"),
        t(l, "ob_review")
    );
    shell(ui, &w, t(l, "nav_profile"), &body)
}

// ---- 2. radar ------------------------------------------------------------

pub fn radar_page(ui: &Ui, info: &SessionInfo) -> String {
    let l = ui.lang;
    let w = Where { step: 2, sid: Some(info.id.as_str()), pid: None };
    let sid = urlenc(&info.id);
    let u = &info.understood;
    let mut understood: Vec<String> = Vec::new();
    if !u.kind.is_empty() {
        understood.push(u.kind.clone());
    }
    if !u.place.is_empty() {
        understood.push(fill(t(l, "rd_near"), &u.place));
    }
    if u.hours > 0 {
        understood.push(fill(t(l, "rd_hours"), &u.hours.to_string()));
    }
    understood.push(t(l, if u.remote_ok { "rd_remote" } else { "rd_onsite" }).to_string());

    let source = if info.source == "live" {
        format!("<span class=\"badge good\">{}</span>", t(l, "rd_live"))
    } else {
        format!("<span class=\"badge maybe\">{}</span>", t(l, "rd_local"))
    };
    let notice = if info.notice.is_empty() {
        String::new()
    } else {
        format!("<div class=\"notice\">{}</div>", esc(&info.notice))
    };
    let skills = if u.skills.is_empty() {
        format!("<p class=\"hint\">{}</p>", t(l, "rd_noskill"))
    } else {
        format!("<p class=\"hint\">{}</p>{}", t(l, "rd_skills"), chips(&u.skills, "ok"))
    };

    let mut body = format!(
        "<div class=\"col wide\">{}<h1>{}</h1><div class=\"row\">{}<span class=\"hint\">{} {}</span></div>{}\
         <h2>{}</h2>{}{}",
        eyebrow(l, 2, "nav_radar"),
        esc(&fill(t(l, "rd_found"), &info.count.to_string())),
        source,
        t(l, "rd_searched"),
        esc(&info.queries.join(" / ")),
        notice,
        t(l, "rd_understood"),
        chips(&understood, ""),
        skills
    );

    if info.count > 0 {
        body.push_str(&format!(
            "<section class=\"card ask\" style=\"margin-top:20px\"><div><h2>{}</h2><p>{}</p></div>\
             <div class=\"row\"><a class=\"btn\" href=\"/s/{sid}/ranking\">{} &rarr;</a>\
             <a class=\"btn ghost\" href=\"#all\">{}</a></div></section>\
             <h2 id=\"all\">{}</h2>",
            t(l, "rd_ask_h"),
            t(l, "rd_ask_p"),
            t(l, "rd_yes"),
            t(l, "rd_no"),
            t(l, "rd_all")
        ));
        for p in info.postings.iter() {
            let home = if p.remote {
                format!(" &middot; {}", t(l, "rd_home"))
            } else {
                String::new()
            };
            body.push_str(&format!(
                "<a class=\"card job\" href=\"/s/{}/p/{}\"><div class=\"body\"><h3>{}</h3>\
                 <div class=\"meta\">{} &middot; {}{}</div></div><span class=\"hint\">{} &rarr;</span></a>",
                sid,
                urlenc(&p.id),
                esc(&p.title),
                esc(&p.company),
                esc(&p.location),
                home,
                t(l, "rd_open")
            ));
        }
    } else {
        body.push_str(&format!(
            "<section class=\"card\"><h2 style=\"margin-top:0\">{}</h2><p>{}</p>\
             <a class=\"btn\" href=\"/start\">{}</a></section>",
            t(l, "rd_none_h"),
            t(l, "rd_none_p"),
            t(l, "rd_change")
        ));
    }
    body.push_str("</div>");
    shell(ui, &w, t(l, "nav_radar"), &body)
}

// ---- 3. ranking ------------------------------------------------------------

fn rank_card(l: Lang, sid: &str, row: &RankRow) -> String {
    let home = if row.remote {
        format!(" &middot; {}", t(l, "rd_home"))
    } else {
        String::new()
    };
    let saved = if row.has_text {
        format!("<span class=\"chip ok\">{}</span>", t(l, "rk_saved"))
    } else {
        String::new()
    };
    let reasons: Vec<String> = row.reasons.iter().chain(row.notes.iter()).cloned().collect();
    let reasons_html = if reasons.is_empty() {
        String::new()
    } else {
        format!("<div class=\"hint\">{}</div>", esc(&reasons.join(" | ")))
    };
    format!(
        "<article class=\"card job\"><div class=\"body\"><div class=\"row\" style=\"gap:8px\"><h3>{}</h3>{}{}</div>\
         <div class=\"meta\">{} &middot; {}{}</div>{}{}{}</div>\
         <div class=\"score\">{}<span class=\"pct\">{} %</span>\
         <a class=\"btn small\" style=\"margin-top:8px\" href=\"/s/{}/p/{}\">{}</a></div></article>",
        esc(&row.title),
        verdict_badge(l, &row.verdict),
        saved,
        esc(&row.company),
        esc(&row.location),
        home,
        chips(&row.matched, "ok"),
        chips(&row.gaps, "gap"),
        reasons_html,
        stars(l, row.percent, false),
        row.percent,
        urlenc(sid),
        urlenc(&row.id),
        t(l, "rk_improve")
    )
}

pub fn ranking_page(ui: &Ui, sid: &str, ranking: &Ranking, all: bool) -> String {
    let l = ui.lang;
    let w = Where { step: 3, sid: Some(sid), pid: None };
    let mut body = format!(
        "<div class=\"col wide\">{}<h1>{}</h1><p class=\"lead\">{}</p>",
        eyebrow(l, 3, "nav_ranking"),
        t(l, "rk_title"),
        t(l, "rk_lead")
    );
    if ranking.hidden > 0 && !all {
        body.push_str(&format!(
            "<p class=\"hint\">{} <a href=\"/s/{}/ranking?all=1\">{}</a></p>",
            esc(&fill(t(l, "rk_hidden"), &ranking.hidden.to_string())),
            urlenc(sid),
            t(l, "rk_show")
        ));
    } else if all {
        body.push_str(&format!(
            "<p class=\"hint\"><a href=\"/s/{}/ranking\">{}</a></p>",
            urlenc(sid),
            t(l, "rk_hide")
        ));
    }
    if ranking.rows.is_empty() {
        body.push_str(&format!("<section class=\"card\">{}</section>", t(l, "rk_empty")));
    } else {
        for row in ranking.rows.iter() {
            body.push_str(&rank_card(l, sid, row));
        }
    }
    body.push_str(&format!("<p class=\"hint\" style=\"margin-top:20px\">{}</p></div>", t(l, "rk_next")));
    shell(ui, &w, t(l, "nav_ranking"), &body)
}

// ---- 4. CV and ATS -------------------------------------------------------

pub fn job_page(ui: &Ui, sid: &str, p: &PostingView, error: Option<&str>) -> String {
    let l = ui.lang;
    let w = Where { step: 4, sid: Some(sid), pid: Some(p.id.as_str()) };
    let base = format!("/s/{}/p/{}", urlenc(sid), urlenc(&p.id));
    let link = if p.url.is_empty() {
        String::new()
    } else {
        format!(
            "<a class=\"btn ghost small\" href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">{} &#8599;</a>",
            esc(&p.url),
            t(l, "jb_open")
        )
    };
    let saved = if p.has_text {
        format!(
            "<div class=\"notice ok\">{} <a href=\"{base}/cv\">{}</a> {} <a href=\"{base}/letter\">{}</a>. {}</div>",
            t(l, "jb_saved"),
            t(l, "jb_see"),
            t(l, "jb_or"),
            t(l, "jb_write"),
            t(l, "jb_again")
        )
    } else {
        String::new()
    };
    let body = format!(
        "<div class=\"col\">{}<h1>{}</h1>\
         <div class=\"row\"><span class=\"hint\">{} &middot; {}</span>{}{}</div>\
         <div style=\"margin-top:16px\">{}{}</div>\
         <section class=\"card\"><h2 style=\"margin-top:0\">{}</h2>\
         <ol class=\"help\"><li>{}</li><li>{}</li><li>{}</li></ol>\
         <form method=\"post\" action=\"{base}/text\" data-busy=\"{}\">\
         <label for=\"posting_text\">{}</label>\
         <textarea id=\"posting_text\" name=\"text\" rows=\"11\" required placeholder=\"{}\"></textarea>\
         <div class=\"row\" style=\"margin-top:14px\"><button class=\"btn\" type=\"submit\">{} &rarr;</button></div></form></section></div>",
        eyebrow(l, 4, "nav_cv"),
        esc(&p.title),
        esc(&p.company),
        esc(&p.location),
        verdict_badge(l, &p.verdict),
        link,
        error_box(error),
        saved,
        t(l, "jb_h"),
        t(l, "jb_s1"),
        t(l, "jb_s2"),
        t(l, "jb_s3"),
        esc(t(l, "jb_busy")),
        t(l, "jb_label"),
        esc(t(l, "jb_ph")),
        t(l, "jb_go")
    );
    shell(ui, &w, &p.title, &body)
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

fn labelled(label: &str, chips_html: String) -> String {
    if chips_html.is_empty() {
        String::new()
    } else {
        format!("<div class=\"lab\">{}</div>{}", esc(label), chips_html)
    }
}

pub fn ats_page(ui: &Ui, sid: &str, pid: &str, title: &str, r: &AtsReport) -> String {
    let l = ui.lang;
    let w = Where { step: 4, sid: Some(sid), pid: Some(pid) };
    let base = format!("/s/{}/p/{}", urlenc(sid), urlenc(pid));
    let tips: String = r.tips.iter().map(|x| format!("<li>{}</li>", esc(x))).collect();
    let summary = if r.summary_suggestion.is_empty() {
        String::new()
    } else {
        format!(
            "<section class=\"card\"><h2 style=\"margin-top:0\">{}</h2><p class=\"hint\">{}</p>\
             <pre class=\"box\" id=\"summary\">{}</pre>\
             <button type=\"button\" class=\"btn ghost small\" data-copy=\"summary\" data-done=\"{}\">{}</button></section>",
            t(l, "at_summary"),
            t(l, "at_summary_p"),
            esc(&r.summary_suggestion),
            esc(t(l, "copied")),
            t(l, "at_copy")
        )
    };
    let body = format!(
        "<div class=\"col wide\">{}<h1>{}</h1>\
         <div class=\"cols2\"><section class=\"card\"><div class=\"row\">{}<div><h2 style=\"margin:0\">{} &middot; {} %</h2>\
         <p class=\"hint\" style=\"margin:4px 0 0\">{}</p></div></div></section>\
         <section class=\"card\"><h2 style=\"margin-top:0\">{}</h2>{}</section></div>\
         <section class=\"card\">{}{}{}{}</section>\
         <section class=\"card\"><h2 style=\"margin-top:0\">{}</h2><ul>{}</ul></section>{}\
         <div class=\"row\"><a class=\"btn\" href=\"{base}/rewrite\">{} &rarr;</a>\
         <a class=\"btn ghost\" href=\"{base}/letter\">{}</a>\
         <a class=\"btn ghost\" href=\"{base}\">{}</a></div></div>",
        eyebrow(l, 4, "nav_cv"),
        esc(&fill(t(l, "at_title"), title)),
        stars(l, r.score, true),
        t(l, "at_score_h"),
        r.score,
        t(l, "at_score_p"),
        t(l, "at_ready"),
        check_list(r),
        labelled(t(l, "at_found"), chips(&r.found, "ok")),
        labelled(t(l, "at_add"), chips(&r.add_to_cv, "warn")),
        labelled(t(l, "at_gaps"), chips(&r.gaps, "gap")),
        labelled(t(l, "at_other"), chips(&r.missing_other, "gap")),
        t(l, "at_change"),
        tips,
        summary,
        t(l, "at_rewrite"),
        t(l, "at_letter"),
        t(l, "at_another")
    );
    shell(ui, &w, t(l, "nav_cv"), &body)
}

// ---- 4b. rewrite the CV ----------------------------------------------------

/// Match banner: green from the threshold on, a warning below it.
fn match_banner(l: Lang, info: Option<&MatchInfo>) -> String {
    let Some(m) = info else { return String::new() };
    let missing = if m.ready || m.missing.is_empty() {
        String::new()
    } else {
        format!(" {}: {}.", esc(t(l, "rw_missing")), esc(&m.missing.join(", ")))
    };
    let (class, key) = if m.ready { ("notice ok", "rw_ready") } else { ("notice", "rw_low") };
    format!(
        "<div class=\"{class}\">{} {}{}<div class=\"hint\" style=\"margin-top:4px\">{}</div></div>",
        stars(l, m.percent, false),
        esc(&fill(t(l, key), &m.percent.to_string())),
        missing,
        t(l, "lt_drafted")
    )
}

pub fn rewrite_questions_page(ui: &Ui, sid: &str, pid: &str, q: &RewriteQuestions) -> String {
    let l = ui.lang;
    let w = Where { step: 4, sid: Some(sid), pid: Some(pid) };
    let base = format!("/s/{}/p/{}", urlenc(sid), urlenc(pid));
    let asks = if q.ask.is_empty() {
        format!("<p class=\"hint\">{}</p>", t(l, "rw_ask_none"))
    } else {
        let boxes: String = q
            .ask
            .iter()
            .map(|s| {
                let checked = if q.have.contains(s) { " checked" } else { "" };
                format!(
                    "<label class=\"pick\"><input type=\"checkbox\" name=\"have\" value=\"{v}\"{checked}> <span>{v}</span></label>",
                    v = esc(s)
                )
            })
            .collect();
        format!("<p class=\"hint\">{}</p><div class=\"picks\">{}</div>", t(l, "rw_ask_p"), boxes)
    };
    let auto = if q.auto.is_empty() { String::new() } else { labelled(t(l, "rw_auto_h"), chips(&q.auto, "warn")) };
    let body = format!(
        "<div class=\"col wide\">{}<h1>{}</h1><p class=\"lead\">{}</p>\
         <form method=\"post\" action=\"{base}/rewrite\" class=\"card\">\
         <div class=\"row\">{}<div>{}</div></div>\
         <h2>{}</h2>{}{}\
         <label class=\"lab\" for=\"name\">{}</label>\
         <input type=\"text\" id=\"name\" name=\"name\" value=\"{}\" maxlength=\"80\">\
         <div class=\"row\" style=\"margin-top:16px\"><button class=\"btn\" type=\"submit\">{} &rarr;</button>\
         <a class=\"btn ghost\" href=\"{base}/cv\">&larr; {}</a></div></form></div>",
        eyebrow(l, 4, "nav_cv"),
        esc(&fill(t(l, "rw_title"), &q.posting.title)),
        t(l, "rw_p"),
        stars(l, q.match_before, true),
        esc(&fill(t(l, "rw_before"), &q.match_before.to_string())),
        t(l, "rw_ask_h"),
        asks,
        auto,
        t(l, "rw_name"),
        esc(&q.name),
        t(l, "rw_go"),
        t(l, "lt_back")
    );
    shell(ui, &w, t(l, "nav_cv"), &body)
}

pub fn rewrite_draft_page(ui: &Ui, sid: &str, pid: &str, title: &str, r: &RewriteResult) -> String {
    let l = ui.lang;
    let w = Where { step: 4, sid: Some(sid), pid: Some(pid) };
    let base = format!("/s/{}/p/{}", urlenc(sid), urlenc(pid));
    let banner = if r.ready {
        format!("<div class=\"notice ok\">{}</div>", esc(&fill(t(l, "rw_ready"), &r.match_after.to_string())))
    } else {
        format!("<div class=\"notice\">{}</div>", esc(&fill(t(l, "rw_low"), &r.match_after.to_string())))
    };
    let body = format!(
        "<div class=\"col wide\">{}<h1>{}</h1><p class=\"lead\">{}</p>{}\
         <div class=\"cols2\"><form method=\"post\" action=\"{base}/rewrite/confirm\" class=\"card\">\
         <textarea id=\"cv\" name=\"text\" rows=\"26\" required>{}</textarea>\
         <div class=\"row\" style=\"margin-top:12px\"><button class=\"btn\" type=\"submit\">{} &rarr;</button>\
         <button type=\"button\" class=\"btn ghost small\" data-copy=\"cv\" data-done=\"{}\">{}</button>\
         <button type=\"button\" class=\"btn ghost small\" data-download=\"cv\" data-name=\"cv.txt\">{}</button></div></form>\
         <section class=\"card\"><div class=\"row\">{}<div><h2 style=\"margin:0\">{}</h2></div></div>{}{}\
         <a class=\"btn ghost small\" href=\"{base}/rewrite\">{}</a></section></div></div>",
        eyebrow(l, 4, "nav_cv"),
        esc(&fill(t(l, "rw_draft_title"), title)),
        t(l, "rw_draft_p"),
        banner,
        esc(&r.draft),
        t(l, "rw_ok"),
        esc(t(l, "copied")),
        t(l, "at_copy"),
        t(l, "lt_dl"),
        stars(l, r.match_after, true),
        esc(&fill(t(l, "rw_after"), &r.match_after.to_string())),
        labelled(t(l, "rw_added"), chips(&r.added, "ok")),
        labelled(t(l, "rw_skipped"), chips(&r.skipped, "gap")),
        t(l, "rw_again")
    );
    shell(ui, &w, t(l, "nav_cv"), &body)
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
        "<div class=\"field\"><label for=\"f_{}\">{}{}</label><div class=\"hint\" style=\"margin:-2px 0 6px\">{}</div>{}</div>",
        esc(&f.key),
        esc(&f.label),
        star,
        esc(&f.hint),
        control
    )
}

pub fn letter_page(ui: &Ui, sid: &str, pid: &str, form: &LetterForm, out: Option<&LetterOut>) -> String {
    let l = ui.lang;
    let w = Where { step: 5, sid: Some(sid), pid: Some(pid) };
    let base = format!("/s/{}/p/{}", urlenc(sid), urlenc(pid));
    let fields: &[FieldSpec] = match out {
        Some(o) => o.fields.as_slice(),
        None => form.fields.as_slice(),
    };
    let inputs: String = fields.iter().map(field_html).collect();
    let banner = match_banner(l, form.match_info.as_ref());
    let result = match out {
        None => format!(
            "<section class=\"card\"><h2 style=\"margin-top:0\">{}</h2><p class=\"hint\">{}</p></section>",
            t(l, "lt_ph_h"),
            t(l, "lt_ph_p")
        ),
        Some(o) => {
            let missing = if o.missing.is_empty() {
                String::new()
            } else {
                format!(
                    "<div class=\"notice\">{}</div>",
                    esc(&fill(t(l, "lt_missing"), &o.missing.join(", ")))
                )
            };
            format!(
                "{}<section class=\"card\"><div class=\"lab\">{}</div><div class=\"box\" id=\"subject\">{}</div>\
                 <div class=\"lab\">{}</div><pre class=\"letter\" id=\"letter\">{}</pre>\
                 <div class=\"row\"><button type=\"button\" class=\"btn small\" data-copy=\"letter\" data-done=\"{}\">{}</button>\
                 <button type=\"button\" class=\"btn ghost small\" data-download=\"letter\" data-name=\"cover-letter.txt\">{}</button></div>\
                 <p class=\"hint\">{}</p></section>",
                missing,
                t(l, "lt_subject"),
                esc(&o.subject),
                t(l, "lt_letter"),
                esc(&o.body),
                esc(t(l, "copied")),
                t(l, "lt_copy"),
                t(l, "lt_dl"),
                t(l, "lt_nosend")
            )
        }
    };
    let body = format!(
        "<div class=\"col wide\">{}<h1>{}</h1>{}\
         <div class=\"cols2\"><form method=\"post\" action=\"{base}/letter\" class=\"card\">{}\
         <div class=\"row\"><button class=\"btn\" type=\"submit\">{} &rarr;</button>\
         <a class=\"btn ghost\" href=\"{base}/cv\">&larr; {}</a></div></form><div>{}</div></div></div>",
        eyebrow(l, 5, "nav_letter"),
        esc(&fill(t(l, "lt_title"), &form.posting.title)),
        banner,
        inputs,
        t(l, "lt_go"),
        t(l, "lt_back"),
        result
    );
    shell(ui, &w, t(l, "nav_letter"), &body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{Check, PostingRef};

    fn ui(lang: Lang) -> Ui {
        Ui { lang, country: String::new() }
    }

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
        let page = onboarding_page(&ui(Lang::En), "</textarea><script>alert(1)</script>", "<b>x</b>", Some("bad <i>"));
        assert!(!page.contains("</textarea><script>alert(1)"));
        assert!(page.contains("&lt;/textarea&gt;&lt;script&gt;"));
        assert!(page.contains("&lt;b&gt;x&lt;/b&gt;"));
        assert!(page.contains("bad &lt;i&gt;"));
    }

    #[test]
    fn onboarding_has_the_cv_box_and_the_description_box() {
        let page = onboarding_page(&ui(Lang::En), "", "", None);
        assert!(page.contains("name=\"cv_text\""));
        assert!(page.contains("name=\"description\""));
        assert!(page.contains("id=\"cvfile\""));
        assert!(page.contains("<html lang=\"en\">"));
    }

    #[test]
    fn landing_page_has_the_sections_and_only_labelled_examples() {
        let page = landing_page(&ui(Lang::En));
        assert!(page.contains("Find your next job"));
        assert!(page.contains("MrNague"));
        assert!(page.contains("JustCode-KL"));
        assert!(page.contains("Example, not real postings"));
        assert!(page.contains("href=\"/start\""));
        assert!(!page.contains("reviews"));
        assert!(landing_page(&ui(Lang::Fr)).contains("Trouve ton prochain emploi"));
        assert!(landing_page(&ui(Lang::De)).contains("Finde deinen nächsten Job"));
    }

    #[test]
    fn language_changes_the_words_and_the_html_lang() {
        let fr = onboarding_page(&ui(Lang::Fr), "", "", None);
        assert!(fr.contains("<html lang=\"fr\">"));
        assert!(fr.contains("Trouvons ton prochain emploi"));
        let de = onboarding_page(&ui(Lang::De), "", "", None);
        assert!(de.contains("Finden wir deinen nächsten Job"));
        assert!(!de.contains("Trouvons"));
    }

    #[test]
    fn the_selected_country_is_marked() {
        let page = onboarding_page(&Ui { lang: Lang::Fr, country: "FR".into() }, "", "", None);
        assert!(page.contains("<option value=\"FR\" selected>"));
    }

    #[test]
    fn sidebar_links_only_reachable_steps() {
        let first = onboarding_page(&ui(Lang::En), "", "", None);
        assert!(first.contains("class=\"off\""));
        assert!(!first.contains("href=\"/s/"));
        assert!(first.contains("href=\"/start\""));
        let ranking = ranking_page(
            &ui(Lang::En),
            "abc",
            &Ranking { count: 1, hidden: 0, notice: String::new(), rows: vec![] },
            false,
        );
        assert!(ranking.contains("href=\"/s/abc\""));
        assert!(ranking.contains("href=\"/s/abc/ranking\""));
        assert!(ranking.contains("aria-current=\"page\""));
    }

    #[test]
    fn ranking_shows_stars_and_escapes_titles() {
        let ranking = Ranking { count: 1, hidden: 2, notice: String::new(), rows: vec![row("<img src=x>")] };
        let page = ranking_page(&ui(Lang::En), "abc", &ranking, false);
        assert!(!page.contains("<img src=x>"));
        assert!(page.contains("&lt;img src=x&gt;"));
        assert!(page.contains("/s/abc/p/ba-1%2F2"));
        assert!(page.contains("--s:3.6"));
        assert!(page.contains("3.6 out of 5"));
        assert!(page.contains("ranking?all=1"));
        assert!(ranking_page(&ui(Lang::De), "abc", &ranking, false).contains("3.6 von 5"));
    }

    #[test]
    fn stars_are_capped_at_five() {
        assert!(stars(Lang::En, 250, false).contains("--s:5.0"));
        assert!(stars(Lang::En, 0, false).contains("--s:0.0"));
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
        let page = ats_page(&ui(Lang::En), "s1", "p1", "Job <b>", &report);
        assert!(page.contains("&lt;kubernetes&gt;"));
        assert!(page.contains("Do &lt;this&gt;"));
        assert!(page.contains("Job &lt;b&gt;"));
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
        let form = LetterForm { posting: pr(), fields: vec![spec("motivation", "")], match_info: None };
        let out = LetterOut {
            subject: "Bewerbung".into(),
            body: "Hallo <script>".into(),
            missing: vec!["Motivation".into()],
            posting: pr(),
            fields: vec![spec("motivation", "a\"b")],
        };
        let page = letter_page(&ui(Lang::En), "s", "p", &form, Some(&out));
        assert!(page.contains("Still empty: Motivation"));
        assert!(page.contains("Hallo &lt;script&gt;"));
        assert!(page.contains("a&quot;b"));
        assert!(!letter_page(&ui(Lang::En), "s", "p", &form, None).contains("Still empty"));
    }

    #[test]
    fn rewrite_pages_escape_text_and_show_the_threshold_message() {
        let q = RewriteQuestions {
            posting: PostingRef { id: "p".into(), title: "Job <b>".into(), company: String::new() },
            name: "A \"B\"".into(),
            match_before: 40,
            ask: vec!["<kubernetes>".into()],
            auto: vec!["sql".into()],
            have: vec![],
        };
        let page = rewrite_questions_page(&ui(Lang::En), "s", "p", &q);
        assert!(page.contains("&lt;kubernetes&gt;"));
        assert!(page.contains("name=\"have\""));
        assert!(page.contains("A &quot;B&quot;"));
        assert!(page.contains("/s/s/p/p/rewrite"));
        let low = RewriteResult {
            draft: "<script>cv".into(),
            match_before: 40,
            match_after: 72,
            ready: false,
            added: vec![],
            skipped: vec!["Kubernetes".into()],
        };
        let page = rewrite_draft_page(&ui(Lang::En), "s", "p", "Job", &low);
        assert!(page.contains("&lt;script&gt;cv"));
        assert!(page.contains("below the 90 %"));
        assert!(page.contains("/rewrite/confirm"));
        let ok = RewriteResult { ready: true, match_after: 93, ..low };
        assert!(rewrite_draft_page(&ui(Lang::En), "s", "p", "Job", &ok).contains("you can apply"));
    }

    #[test]
    fn match_banner_warns_below_the_threshold() {
        let low = MatchInfo { percent: 60, ready: false, threshold: 90, missing: vec!["kubernetes".into()] };
        let html = match_banner(Lang::En, Some(&low));
        assert!(html.contains("not recommended") && html.contains("kubernetes"));
        let ok = MatchInfo { percent: 95, ready: true, threshold: 90, missing: vec![] };
        assert!(match_banner(Lang::En, Some(&ok)).contains("notice ok"));
        assert_eq!(match_banner(Lang::En, None), "");
    }
}
