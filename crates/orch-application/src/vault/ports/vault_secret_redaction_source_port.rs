//! Loads vault literals for journal redaction (server-side only).

use crate::shared::ports::PortError;

/// One secret literal paired with its vault reference label.
#[derive(Debug, Clone)]
/// One vault literal loaded for journal redaction.
pub struct VaultSecretRedactionLiteral {
    /// Token embedded in `[REDACTED:vault:…]`.
    pub reference_label: String,
    /// Secret value to mask (never log).
    pub plaintext: String,
}

/// Outbound port for assembling redaction patterns without leaking values in logs.
#[async_trait::async_trait]
pub trait VaultSecretRedactionSourcePort: Send + Sync {
    /// Returns active secret literals for redaction (never log this output).
    async fn load_redaction_literals(&self) -> Result<Vec<VaultSecretRedactionLiteral>, PortError>;
}
