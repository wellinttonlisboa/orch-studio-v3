//! Loads vault literals for journal redaction (server-side only).

use crate::shared::ports::PortError;

/// One secret literal paired with its vault reference label.
#[derive(Clone)]
pub struct VaultSecretRedactionLiteral {
    /// Token embedded in `[REDACTED:vault:…]`.
    pub reference_label: String,
    /// Secret value to mask (never log).
    pub plaintext: String,
}

impl std::fmt::Debug for VaultSecretRedactionLiteral {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VaultSecretRedactionLiteral")
            .field("reference_label", &self.reference_label)
            .field("plaintext", &"[REDACTED]")
            .finish()
    }
}

/// Outbound port for assembling redaction patterns without leaking values in logs.
#[async_trait::async_trait]
pub trait VaultSecretRedactionSourcePort: Send + Sync {
    /// Returns active secret literals for redaction (never log this output).
    async fn load_redaction_literals(&self) -> Result<Vec<VaultSecretRedactionLiteral>, PortError>;
}

#[cfg(test)]
mod tests {
    use super::VaultSecretRedactionLiteral;

    #[test]
    fn debug_output_never_contains_plaintext() {
        const PLAIN: &str = "vault-api-key-secret";
        let literal = VaultSecretRedactionLiteral {
            reference_label: "openai".to_string(),
            plaintext: PLAIN.to_string(),
        };
        let dbg = format!("{literal:?}");
        assert!(!dbg.contains(PLAIN));
        assert!(dbg.contains("openai"));
    }
}
