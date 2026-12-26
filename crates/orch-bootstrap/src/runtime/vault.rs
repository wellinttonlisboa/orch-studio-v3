//! Secrets.

use super::OrchRuntime;
use super::foundation::Foundation;
use orch_application::shared::ports::PortError;
use orch_application::vault::ports::{
    SecretMetadataRepository, SecretStorePort, VaultSecretRedactionSourcePort,
};
use orch_infrastructure::vault::{
    CompositeSecretStore, SqliteSecretMetadataRepository, VaultSecretRedactionSource,
};
use std::sync::Arc;

/// Secrets.
pub(super) struct VaultPorts {
    pub(super) secret_store: Arc<dyn SecretStorePort>,
    pub(super) secret_metadata: Arc<dyn SecretMetadataRepository>,
    pub(super) vault_secret_redaction: Arc<dyn VaultSecretRedactionSourcePort>,
}

impl VaultPorts {
    pub(super) async fn wire(base: &Foundation) -> Result<Self, PortError> {
        let secret_store: Arc<dyn SecretStorePort> = if base.isolated {
            Arc::new(CompositeSecretStore::bootstrap_encrypted_fallback(&base.config_dir)?)
        } else {
            Arc::new(CompositeSecretStore::bootstrap_production(&base.config_dir).await?)
        };
        let secret_metadata: Arc<dyn SecretMetadataRepository> =
            Arc::new(SqliteSecretMetadataRepository::new(base.database.clone()));
        let vault_secret_redaction: Arc<dyn VaultSecretRedactionSourcePort> =
            Arc::new(VaultSecretRedactionSource::new(
                Arc::clone(&secret_metadata),
                Arc::clone(&secret_store),
            ));
        Ok(Self { secret_store, secret_metadata, vault_secret_redaction })
    }
}

impl OrchRuntime {
    /// Vault literals for journal redaction.
    #[must_use]
    pub fn vault_secret_redaction(&self) -> &dyn VaultSecretRedactionSourcePort {
        self.vault.vault_secret_redaction.as_ref()
    }

    /// OS vault secret byte store (PR-02).
    #[must_use]
    pub fn secret_store(&self) -> &dyn SecretStorePort {
        self.vault.secret_store.as_ref()
    }

    /// Vault metadata repository for hub counts and UI (PR-02).
    #[must_use]
    pub fn secret_metadata(&self) -> &dyn SecretMetadataRepository {
        self.vault.secret_metadata.as_ref()
    }

    /// Shared vault metadata handle for parallel hub assembly.
    #[must_use]
    pub fn secret_metadata_arc(&self) -> Arc<dyn SecretMetadataRepository> {
        Arc::clone(&self.vault.secret_metadata)
    }
}
