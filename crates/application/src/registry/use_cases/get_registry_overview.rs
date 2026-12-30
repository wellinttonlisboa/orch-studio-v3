//! Registry page of a project.

use domain::RegistryOverview;

use crate::registry::registry_workspace::RegistryWorkspace;
use crate::shared::ports::PortError;

/// Overview of a project.
pub struct GetRegistryOverviewQuery {
    /// Project id.
    pub project_id: String,
}

/// Loads registries, effective items, cache, and lockfile.
pub struct GetRegistryOverviewHandler<'a> {
    workspace: &'a RegistryWorkspace,
}

impl<'a> GetRegistryOverviewHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(workspace: &'a RegistryWorkspace) -> Self {
        Self { workspace }
    }

    /// Loads the overview. Registries are fetched so status is current.
    pub async fn handle(
        &self,
        query: GetRegistryOverviewQuery,
    ) -> Result<RegistryOverview, PortError> {
        let project_id = self.workspace.require_project(&query.project_id).await?;
        let registries = self.workspace.catalog.list().await?;
        let lock = self.workspace.lock.load(&project_id).await?;
        for registry in registries {
            match self.workspace.cache.fetch(&registry).await {
                Ok(remote) => {
                    let locked =
                        lock.of_layer(registry.layer()).map(|entry| entry.commit().clone());
                    let updates = locked.as_ref().is_none_or(|commit| {
                        commit.as_str() != remote.as_str()
                            && !remote.as_str().starts_with(commit.as_str())
                            && !commit.as_str().starts_with(remote.as_str())
                    });
                    let status = if updates {
                        domain::RegistryStatus::UpdatesAvailable
                    } else {
                        domain::RegistryStatus::UpToDate
                    };
                    self.workspace.catalog.save(&registry.with_status(status)).await?;
                }
                Err(_) => {
                    self.workspace.catalog.save(&registry.failed("registry.sync_failed")).await?;
                }
            }
        }
        self.workspace.overview(&project_id).await
    }
}
