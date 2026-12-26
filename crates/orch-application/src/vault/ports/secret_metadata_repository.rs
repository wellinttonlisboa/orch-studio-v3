//! Metadata persistence for vault secrets (no raw values).

use orch_domain::{SecretKey, SecretMetadata, SecretScope};

use crate::shared::ports::PortError;

/// SQLite metadata for vault entries.
#[async_trait::async_trait]
pub trait SecretMetadataRepository: Send + Sync {
    /// Lists metadata for a scope.
    async fn list(&self, scope: &SecretScope) -> Result<Vec<SecretMetadata>, PortError>;

    /// Finds metadata for scope+key.
    async fn find(
        &self,
        scope: &SecretScope,
        key: &SecretKey,
    ) -> Result<Option<SecretMetadata>, PortError>;

    /// Saves metadata row.
    async fn save(&self, metadata: &SecretMetadata) -> Result<(), PortError>;

    /// Deletes metadata row.
    async fn delete(&self, scope: &SecretScope, key: &SecretKey) -> Result<(), PortError>;

    /// Counts secrets in a project scope (for hub rollup).
    async fn count_for_project(
        &self,
        project_id: &orch_domain::ProjectId,
    ) -> Result<u32, PortError>;

    /// Counts global secrets.
    async fn count_global(&self) -> Result<u32, PortError>;

    /// Lists every metadata row (all scopes) for server-side redaction.
    async fn list_every(&self) -> Result<Vec<SecretMetadata>, PortError>;
}
