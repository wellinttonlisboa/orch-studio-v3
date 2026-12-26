//! [`SecretRedactor`] masks vault secret literals in journal text.

/// Minimum secret length to avoid false-positive redaction.
pub const SECRET_REDACTION_MIN_LEN: usize = 6;

/// One literal to replace with a vault-scoped token.
#[derive(Clone)]
pub struct SecretRedactionPattern {
    reference: String,
    literal: String,
    url_encoded: Option<String>,
}

impl SecretRedactionPattern {
    /// Builds patterns for a secret value and vault reference label.
    #[must_use]
    pub fn new(reference: String, literal: String) -> Option<Self> {
        let trimmed = literal.trim();
        if trimmed.len() < SECRET_REDACTION_MIN_LEN {
            return None;
        }
        let url_encoded = percent_encode(trimmed);
        Some(Self {
            reference,
            literal: trimmed.to_owned(),
            url_encoded: (url_encoded != trimmed).then_some(url_encoded),
        })
    }

    fn replacement_token(&self) -> String {
        if self.reference.is_empty() {
            "[REDACTED]".to_owned()
        } else {
            format!("[REDACTED:vault:{}]", self.reference)
        }
    }
}

impl std::fmt::Debug for SecretRedactionPattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecretRedactionPattern")
            .field("reference", &self.reference)
            .field("literal", &"[REDACTED]")
            .field("url_encoded", &self.url_encoded.as_ref().map(|_| "[REDACTED]"))
            .finish()
    }
}

/// Replaces known secret literals in free text (longest match first).
#[derive(Clone, Default)]
pub struct SecretRedactor {
    patterns: Vec<SecretRedactionPattern>,
}

impl SecretRedactor {
    /// Builds a redactor from `(reference, plaintext)` pairs, ignoring short values.
    #[must_use]
    pub fn from_pairs(pairs: Vec<(String, String)>) -> Self {
        let mut patterns: Vec<SecretRedactionPattern> = pairs
            .into_iter()
            .filter_map(|(reference, literal)| SecretRedactionPattern::new(reference, literal))
            .collect();
        patterns.sort_by_key(|left| std::cmp::Reverse(left.literal.len()));
        Self { patterns }
    }

    /// Applies redaction to `text`.
    #[must_use]
    pub fn redact(&self, text: &str) -> String {
        if self.patterns.is_empty() || text.is_empty() {
            return text.to_owned();
        }
        let mut out = text.to_owned();
        for pattern in &self.patterns {
            if out.contains(&pattern.literal) {
                out = out.replace(&pattern.literal, &pattern.replacement_token());
            }
            if let Some(encoded) = &pattern.url_encoded
                && out.contains(encoded)
            {
                out = out.replace(encoded, &pattern.replacement_token());
            }
        }
        out
    }
}

impl std::fmt::Debug for SecretRedactor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecretRedactor").field("pattern_count", &self.patterns.len()).finish()
    }
}

fn percent_encode(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() * 3);
    for byte in raw.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => {
                out.push('%');
                out.push(char::from(HEX[(byte >> 4) as usize]));
                out.push(char::from(HEX[(byte & 0x0f) as usize]));
            }
        }
    }
    out
}

const HEX: [u8; 16] = *b"0123456789ABCDEF";

#[cfg(test)]
mod tests {
    use super::{SECRET_REDACTION_MIN_LEN, SecretRedactor};

    #[test]
    fn skips_secrets_shorter_than_minimum() {
        let redactor = SecretRedactor::from_pairs(vec![
            ("ref".to_string(), "short".to_string()),
            ("long-ref".to_string(), "longer-secret-value".to_string()),
        ]);
        assert!(redactor.patterns.len() < 2);
        assert!(SECRET_REDACTION_MIN_LEN > "short".len());
    }

    #[test]
    fn longest_literal_wins_when_nested() {
        let redactor = SecretRedactor::from_pairs(vec![
            ("inner".to_string(), "alpha-beta".to_string()),
            ("outer".to_string(), "prefix-alpha-beta-suffix".to_string()),
        ]);
        let out = redactor.redact("prefix-alpha-beta-suffix token");
        assert!(out.contains("[REDACTED:vault:outer]"));
        assert!(!out.contains("alpha-beta"));
    }

    #[test]
    fn url_encoded_form_is_masked() {
        let redactor =
            SecretRedactor::from_pairs(vec![("api".to_string(), "key=value&token".to_string())]);
        let encoded = "key%3Dvalue%26token";
        let out = redactor.redact(encoded);
        assert_eq!(out, "[REDACTED:vault:api]");
    }

    #[test]
    fn debug_output_never_contains_plaintext_secrets() {
        use super::SecretRedactionPattern;

        const PLAIN: &str = "super-secret-plaintext-value";
        let pattern = SecretRedactionPattern::new("vault-ref".to_string(), PLAIN.to_string())
            .expect("pattern");
        let pattern_dbg = format!("{pattern:?}");
        assert!(!pattern_dbg.contains(PLAIN));
        assert!(pattern_dbg.contains("vault-ref"));

        let redactor = SecretRedactor::from_pairs(vec![("r".to_string(), PLAIN.to_string())]);
        let redactor_dbg = format!("{redactor:?}");
        assert!(!redactor_dbg.contains(PLAIN));
        assert!(redactor_dbg.contains("pattern_count"));
    }
}
