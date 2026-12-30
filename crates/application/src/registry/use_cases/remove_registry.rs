//! Remove a registry.

use crate::registry::registry_workspace::RegistryWorkspace;
use crate::shared::ports::PortError;

/// Removes a registry.
pub struct RemoveRegistryQuery {
    /// Registry id.
    pub registry_id: String,
    /// Project whose lockfile loses the pin. Empty skips the lockfile.
    pub project_id: String,
}

/// Removes a registry from the catalog and the project lockfile.
pub struct RemoveRegistryHandler<'a> {
    workspace: &'a RegistryWorkspace,
}

impl<'a> RemoveRegistryHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(workspace: &'a RegistryWorkspace) -> Self {
        Self { workspace }
    }

    /// Removes the registry.
    pub async fn handle(&self, query: RemoveRegistryQuery) -> Result<(), PortError> {
        let registry = self.workspace.require_registry(&query.registry_id).await?;
        self.workspace.catalog.remove(registry.id()).await?;
        if !query.project_id.is_empty() {
            let project_id = self.workspace.require_project(&query.project_id).await?;
            let lock = self.workspace.lock.load(&project_id).await?;
            self.workspace.lock.save(&project_id, &lock.without_layer(registry.layer())).await?;
        }
        Ok(())
    }
}
