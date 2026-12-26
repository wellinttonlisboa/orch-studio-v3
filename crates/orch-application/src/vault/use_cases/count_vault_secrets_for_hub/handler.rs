//! [`CountVaultSecretsForHubHandler`].

use super::output::CountVaultSecretsForHubOutput;
use super::query::CountVaultSecretsForHubQuery;
use crate::shared::ports::PortError;
use crate::vault::ports::SecretMetadataRepository;

/// Aggregates vault metadata counts for the projects hub.
pub struct CountVaultSecretsForHubHandler<'a> {
    metadata: &'a dyn SecretMetadataRepository,
}

impl<'a> CountVaultSecretsForHubHandler<'a> {
    /// Creates the handler.
    pub const fn new(metadata: &'a dyn SecretMetadataRepository) -> Self {
        Self { metadata }
    }

    /// Returns global and per-project secret counts.
    pub async fn handle(
        &self,
        query: CountVaultSecretsForHubQuery,
    ) -> Result<CountVaultSecretsForHubOutput, PortError> {
        let global_secret_count = self.metadata.count_global().await?;
        let project_secret_count = self.metadata.count_for_project(&query.project_id).await?;
        Ok(CountVaultSecretsForHubOutput { global_secret_count, project_secret_count })
    }
}
