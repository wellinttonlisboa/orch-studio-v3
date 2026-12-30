//! Trust executable registry items by content hash.

use crate::registry::registry_workspace::RegistryWorkspace;
use crate::shared::ports::PortError;

/// Trust hashes of a project.
pub struct TrustRegistryExecutablesQuery {
    /// Project id.
    pub project_id: String,
    /// SHA-256 hex digests.
    pub hashes: Vec<String>,
}

/// Stores each hash in TrustedCommands.
pub struct TrustRegistryExecutablesHandler<'a> {
    workspace: &'a RegistryWorkspace,
}

impl<'a> TrustRegistryExecutablesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(workspace: &'a RegistryWorkspace) -> Self {
        Self { workspace }
    }

    /// Trusts the hashes.
    pub async fn handle(&self, query: TrustRegistryExecutablesQuery) -> Result<(), PortError> {
        let project_id = self.workspace.require_project(&query.project_id).await?;
        for hash in query.hashes {
            let hash = domain::ContentHash::new(hash).map_err(PortError::rejected)?;
            self.workspace.trusted.trust(&project_id, &hash.trust_key()).await?;
        }
        Ok(())
    }
}
