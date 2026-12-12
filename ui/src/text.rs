//! Two small text helpers: HTML escaping and percent-encoding.

/// Makes text safe to put inside HTML. Every piece of text that comes from a
/// posting or from the user goes through this before it reaches a page.
pub fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// Percent-encodes everything except letters, digits and `-_.~`, so that an
/// id can be placed safely inside a URL path.
pub fn urlenc(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_html_special_characters() {
        assert_eq!(
            esc("<a href=\"x\">&'"),
            "&lt;a href=&quot;x&quot;&gt;&amp;&#39;"
        );
    }

    #[test]
    fn leaves_plain_text_alone() {
        assert_eq!(esc("Werkstudent (m/w/d)"), "Werkstudent (m/w/d)");
    }

    #[test]
    fn percent_encodes_everything_but_unreserved_characters() {
        assert_eq!(urlenc("ba-1/2 ä"), "ba-1%2F2%20%C3%A4");
        assert_eq!(urlenc("ml-vision-01"), "ml-vision-01");
    }
}
