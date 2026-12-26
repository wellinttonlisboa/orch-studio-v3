//! [`VaultSecretRedactionSourcePort`] adapter.

use orch_application::shared::ports::PortError;
use orch_application::vault::ports::{
    SecretMetadataRepository, SecretStorePort, VaultSecretRedactionLiteral,
    VaultSecretRedactionSourcePort,
};
use orch_domain::{SecretMetadata, SecretRef};

/// Loads vault literals for journal redaction.
pub struct VaultSecretRedactionSource {
    metadata: std::sync::Arc<dyn SecretMetadataRepository>,
    store: std::sync::Arc<dyn SecretStorePort>,
}

impl VaultSecretRedactionSource {
    /// Wires metadata + secret store ports.
    #[must_use]
    pub fn new(
        metadata: std::sync::Arc<dyn SecretMetadataRepository>,
        store: std::sync::Arc<dyn SecretStorePort>,
    ) -> Self {
        Self { metadata, store }
    }

    fn metadata_to_ref(metadata: &SecretMetadata) -> SecretRef {
        SecretRef::new(metadata.scope().clone(), metadata.key().clone())
    }
}

#[async_trait::async_trait]
impl VaultSecretRedactionSourcePort for VaultSecretRedactionSource {
    async fn load_redaction_literals(&self) -> Result<Vec<VaultSecretRedactionLiteral>, PortError> {
        let rows = self.metadata.list_every().await?;
        let mut literals = Vec::new();
        for meta in rows {
            let reference = Self::metadata_to_ref(&meta);
            let reference_label = reference.canonical();
            let Some(bytes) = self.store.get(&reference).await? else {
                continue;
            };
            let plaintext = String::from_utf8_lossy(&bytes).into_owned();
            literals.push(VaultSecretRedactionLiteral { reference_label, plaintext });
        }
        Ok(literals)
    }
}
