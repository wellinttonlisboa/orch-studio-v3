//! [`UpsertSecretHandler`].

use orch_domain::{SecretMetadata, SecretRef};

use super::output::UpsertSecretOutput;
use super::query::UpsertSecretQuery;
use crate::shared::ports::{Clock, PortError, domain_unix_ms};
use crate::vault::ports::{SecretMetadataRepository, SecretStorePort};

/// Writes secret bytes to the OS vault and metadata to SQLite.
pub struct UpsertSecretHandler<'a> {
    store: &'a dyn SecretStorePort,
    metadata: &'a dyn SecretMetadataRepository,
    clock: &'a dyn Clock,
}

impl<'a> UpsertSecretHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        store: &'a dyn SecretStorePort,
        metadata: &'a dyn SecretMetadataRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { store, metadata, clock }
    }

    /// Upserts metadata and secret bytes.
    pub async fn handle(&self, query: UpsertSecretQuery) -> Result<UpsertSecretOutput, PortError> {
        let reference = SecretRef::new(query.scope.clone(), query.key.clone());
        self.store.put(&reference, &query.value).await?;

        let now = domain_unix_ms(self.clock)?;
        let saved = if let Some(mut existing) = self.metadata.find(&query.scope, &query.key).await?
        {
            existing.update_details(
                query.label,
                query.description,
                query.allowed_agent_profile_slugs,
                now,
            );
            existing
        } else {
            SecretMetadata::new(
                query.scope,
                query.key,
                query.label,
                query.description,
                query.allowed_agent_profile_slugs,
                now,
            )
        };
        self.metadata.save(&saved).await?;
        Ok(UpsertSecretOutput { metadata: saved })
    }
}
