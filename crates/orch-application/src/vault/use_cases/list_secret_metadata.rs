//! List secret metadata use case.

use crate::shared::ports::PortError;
use crate::vault::ports::SecretMetadataRepository;
use orch_domain::{SecretMetadata, SecretScope};

/// Lists vault metadata for a scope (no secret values).
pub struct ListSecretMetadataQuery {
    /// Global or project partition.
    pub scope: SecretScope,
}

/// Metadata rows for a vault scope.
pub struct ListSecretMetadataOutput {
    /// Metadata entries sorted by key.
    pub items: Vec<SecretMetadata>,
}

/// Lists secret metadata without exposing raw values.
pub struct ListSecretMetadataHandler<'a> {
    metadata: &'a dyn SecretMetadataRepository,
}

impl<'a> ListSecretMetadataHandler<'a> {
    /// Creates the handler.
    pub const fn new(metadata: &'a dyn SecretMetadataRepository) -> Self {
        Self { metadata }
    }

    /// Returns metadata rows for the scope.
    pub async fn handle(
        &self,
        query: ListSecretMetadataQuery,
    ) -> Result<ListSecretMetadataOutput, PortError> {
        let mut items = self.metadata.list(&query.scope).await?;
        items.sort_by(|left, right| left.key().as_str().cmp(right.key().as_str()));
        Ok(ListSecretMetadataOutput { items })
    }
}
