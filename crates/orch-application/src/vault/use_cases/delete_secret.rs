//! Delete secret use case.

use crate::shared::ports::PortError;
use crate::vault::ports::{SecretMetadataRepository, SecretStorePort};
use orch_domain::{SecretKey, SecretRef, SecretScope};

/// Deletes a vault secret and its metadata.
pub struct DeleteSecretQuery {
    /// Vault partition.
    pub scope: SecretScope,
    /// Secret key.
    pub key: SecretKey,
}

/// Removes secret bytes and metadata.
pub struct DeleteSecretHandler<'a> {
    store: &'a dyn SecretStorePort,
    metadata: &'a dyn SecretMetadataRepository,
}

impl<'a> DeleteSecretHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        store: &'a dyn SecretStorePort,
        metadata: &'a dyn SecretMetadataRepository,
    ) -> Self {
        Self { store, metadata }
    }

    /// Deletes the secret when metadata exists.
    pub async fn handle(&self, query: DeleteSecretQuery) -> Result<(), PortError> {
        let exists = self.metadata.find(&query.scope, &query.key).await?;
        if exists.is_none() {
            return Err(PortError::NotFound("vault secret not found".into()));
        }
        let reference = SecretRef::new(query.scope.clone(), query.key.clone());
        self.store.delete(&reference).await?;
        self.metadata.delete(&query.scope, &query.key).await?;
        Ok(())
    }
}
