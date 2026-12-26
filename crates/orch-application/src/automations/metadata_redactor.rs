//! Vault metadata–only redaction for automation summaries.

use orch_domain::{SECRET_REDACTION_MIN_LEN, SecretMetadata, SecretRedactor, SecretRef};

use crate::shared::ports::PortError;
use crate::vault::ports::SecretMetadataRepository;

/// Builds a [`SecretRedactor`] from vault metadata references (no secret values).
pub async fn redactor_from_vault_metadata(
    metadata: &dyn SecretMetadataRepository,
) -> Result<SecretRedactor, PortError> {
    let rows = metadata.list_every().await?;
    let pairs = rows.into_iter().filter_map(metadata_reference_pair).collect();
    Ok(SecretRedactor::from_pairs(pairs))
}

fn metadata_reference_pair(meta: SecretMetadata) -> Option<(String, String)> {
    let reference = SecretRef::new(meta.scope().clone(), meta.key().clone()).canonical();
    if reference.len() < SECRET_REDACTION_MIN_LEN {
        return None;
    }
    Some((reference.clone(), reference))
}

/// Redacts `text` using metadata references when the redactor has patterns.
#[must_use]
pub fn redact_optional(redactor: &SecretRedactor, text: &str) -> String {
    redactor.redact(text)
}
