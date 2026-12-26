//! Builds [`SecretRedactor`] instances from vault secret values.

use orch_domain::SecretRedactor;

use crate::shared::ports::PortError;
use crate::vault::ports::VaultSecretRedactionSourcePort;

/// Loads vault plaintext literals and builds a redactor (never log the result).
pub async fn build_secret_redactor(
    source: &dyn VaultSecretRedactionSourcePort,
) -> Result<SecretRedactor, PortError> {
    let literals = source.load_redaction_literals().await?;
    let pairs = literals.into_iter().map(|row| (row.reference_label, row.plaintext)).collect();
    Ok(SecretRedactor::from_pairs(pairs))
}

/// Applies redaction when `text` is non-empty.
#[must_use]
pub fn redact_text(redactor: &SecretRedactor, text: &str) -> String {
    redactor.redact(text)
}
