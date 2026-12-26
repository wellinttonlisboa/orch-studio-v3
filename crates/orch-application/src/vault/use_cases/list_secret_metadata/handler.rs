//! [`ListSecretMetadataHandler`].

use super::output::ListSecretMetadataOutput;
use super::query::ListSecretMetadataQuery;
use crate::shared::ports::PortError;
use crate::vault::ports::SecretMetadataRepository;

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
