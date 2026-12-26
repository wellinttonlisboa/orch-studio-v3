//! [`ResolveAuthorizedSecretHandler`].

use orch_domain::SecretRef;

use super::output::ResolveAuthorizedSecretOutput;
use super::query::ResolveAuthorizedSecretQuery;
use crate::shared::ports::PortError;
use crate::vault::ports::{SecretMetadataRepository, SecretStorePort};

/// Loads secret bytes when metadata allows the requesting profile.
pub struct ResolveAuthorizedSecretHandler<'a> {
    store: &'a dyn SecretStorePort,
    metadata: &'a dyn SecretMetadataRepository,
}

impl<'a> ResolveAuthorizedSecretHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        store: &'a dyn SecretStorePort,
        metadata: &'a dyn SecretMetadataRepository,
    ) -> Self {
        Self { store, metadata }
    }

    /// Resolves secret bytes for an authorized agent profile.
    pub async fn handle(
        &self,
        query: ResolveAuthorizedSecretQuery,
    ) -> Result<ResolveAuthorizedSecretOutput, PortError> {
        let meta = self
            .metadata
            .find(&query.scope, &query.key)
            .await?
            .ok_or_else(|| PortError::NotFound("vault secret not found".into()))?;

        if !meta.allows_profile(&query.agent_profile_slug) {
            return Err(PortError::Unauthorized(
                "agent profile not allowed to resolve this secret".into(),
            ));
        }

        let reference = SecretRef::new(query.scope, query.key);
        let value = self
            .store
            .get(&reference)
            .await?
            .ok_or_else(|| PortError::NotFound("vault secret value missing".into()))?;

        Ok(ResolveAuthorizedSecretOutput { value })
    }
}
