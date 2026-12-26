//! Tests for metadata-only redaction.

#[cfg(test)]
mod tests {
    use orch_domain::SECRET_REDACTION_MIN_LEN;

    use super::super::metadata_redactor::redact_optional;
    use orch_domain::SecretRedactor;

    #[test]
    fn redacts_long_vault_reference_tokens() {
        let reference = "global:openai_api_key_token";
        assert!(reference.len() >= SECRET_REDACTION_MIN_LEN);
        let redactor =
            SecretRedactor::from_pairs(vec![(reference.to_owned(), reference.to_owned())]);
        let input = format!("prefix {reference} suffix");
        let out = redact_optional(&redactor, &input);
        assert_ne!(out, input);
        assert!(out.contains("[REDACTED:vault:"));
        assert!(!out.contains(&format!("prefix {reference} suffix")));
    }
}
