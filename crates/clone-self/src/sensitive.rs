//! Secret-like pattern detection and redaction for safe diagnostics.

use regex::Regex;

const SECRET_PATTERNS: &[&str] = &[
    r"-----BEGIN [A-Z ]*PRIVATE KEY-----",
    r"\bsk-[A-Za-z0-9_-]{20,}",
    r"\bgh[pousr]_[A-Za-z0-9]{30,}",
    r"\bAKIA[0-9A-Z]{16}\b",
    r"\bxox[abprs]-[A-Za-z0-9-]{10,}",
];

pub fn find_secret_patterns(text: &str) -> Vec<&'static str> {
    SECRET_PATTERNS
        .iter()
        .copied()
        .filter(|pattern| {
            Regex::new(pattern)
                .expect("static secret regex")
                .is_match(text)
        })
        .collect()
}

/// Replace secret-like tokens with `[REDACTED]` before a value can reach an error message.
pub fn redact_sensitive(text: &str) -> String {
    let mut redacted = text.to_string();
    for pattern in SECRET_PATTERNS {
        let regex = Regex::new(pattern).expect("static secret regex");
        redacted = regex.replace_all(&redacted, "[REDACTED]").into_owned();
    }
    redacted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_known_secret_patterns() {
        let secret = format!("sk-{}", "z".repeat(24));
        let text = format!("token={secret}&other=ok");
        let redacted = redact_sensitive(&text);
        assert!(!redacted.contains(&secret));
        assert!(redacted.contains("[REDACTED]"));
        assert!(redacted.contains("other=ok"));
    }

    #[test]
    fn leaves_ordinary_text_unchanged() {
        assert_eq!(redact_sensitive("Đức / demo-self / C:\\notes"), "Đức / demo-self / C:\\notes");
    }
}
