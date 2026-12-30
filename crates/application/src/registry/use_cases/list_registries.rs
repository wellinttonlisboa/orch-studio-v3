//! List configured registries.

use domain::Registry;

use crate::registry::registry_workspace::RegistryWorkspace;
use crate::shared::ports::PortError;

/// Lists registries.
pub struct ListRegistriesHandler<'a> {
    workspace: &'a RegistryWorkspace,
}

impl<'a> ListRegistriesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(workspace: &'a RegistryWorkspace) -> Self {
        Self { workspace }
    }

    /// Lists registries, Organization first.
    pub async fn handle(&self) -> Result<Vec<Registry>, PortError> {
        let mut registries = self.workspace.catalog.list().await?;
        registries.sort_by_key(|registry| registry.layer().rank());
        Ok(registries)
    }
}
