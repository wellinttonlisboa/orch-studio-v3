//! UTF-8-safe string truncation for CLI excerpts.

/// Truncates `text` to at most `byte_limit` bytes without splitting a code point.
#[must_use]
pub fn truncate_utf8_at_byte_limit(text: &str, byte_limit: usize) -> String {
    if text.len() <= byte_limit {
        return text.to_owned();
    }
    let end = text.floor_char_boundary(byte_limit);
    let mut cut = text[..end].to_owned();
    cut.push_str("\n…");
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncates_on_char_boundary_with_multibyte_text() {
        let text = format!("{}ção🎉", "a".repeat(1_995));
        assert!(text.len() > 2_000);
        let cut = truncate_utf8_at_byte_limit(&text, 2_000);
        assert!(cut.len() <= 2_000 + 4);
        assert!(std::str::from_utf8(cut.as_bytes()).is_ok());
    }
}
