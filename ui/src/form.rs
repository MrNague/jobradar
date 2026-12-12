//! Reads an HTML form body (`application/x-www-form-urlencoded`).
//!
//! The body is kept as a list of (key, value) pairs rather than a struct,
//! because a form can repeat a key (one `attachment` per ticked box).

pub struct Form {
    pairs: Vec<(String, String)>,
}

impl Form {
    pub fn parse(bytes: &[u8]) -> Form {
        Form {
            pairs: form_urlencoded::parse(bytes).into_owned().collect(),
        }
    }

    /// The first value for a key, if there is one.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.pairs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// The first value for a key, or an empty string.
    pub fn text(&self, key: &str) -> String {
        self.get(key).unwrap_or("").to_string()
    }

    /// Every (key, value) pair, in order.
    pub fn entries(&self) -> &[(String, String)] {
        &self.pairs
    }

    /// Every value for a key, in order.
    pub fn all(&self, key: &str) -> Vec<String> {
        self.pairs
            .iter()
            .filter(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_decodes_values() {
        let form = Form::parse(b"to=hr%40firma.de&body=Hallo+Welt%0AZeile+2");
        assert_eq!(form.get("to"), Some("hr@firma.de"));
        assert_eq!(form.text("body"), "Hallo Welt\nZeile 2");
        assert_eq!(form.get("missing"), None);
        assert_eq!(form.text("missing"), "");
    }

    #[test]
    fn repeated_keys_are_collected_in_order() {
        let form = Form::parse(b"attachment=cv.pdf&x=1&attachment=grades.pdf");
        assert_eq!(
            form.all("attachment"),
            vec!["cv.pdf".to_string(), "grades.pdf".to_string()]
        );
        assert!(form.all("nothing").is_empty());
    }
}
