//! List workspaces.

use std::sync::Arc;

use domain::Workspace;

use crate::shared::ports::PortError;
use crate::workspace::ports::WorkspaceCatalog;

/// Lists every workspace.
pub struct ListWorkspacesHandler {
    catalog: Arc<dyn WorkspaceCatalog>,
}

impl ListWorkspacesHandler {
    /// Creates the handler.
    #[must_use]
    pub fn new(catalog: Arc<dyn WorkspaceCatalog>) -> Self {
        Self { catalog }
    }

    /// Lists workspaces.
    pub async fn handle(&self) -> Result<Vec<Workspace>, PortError> {
        self.catalog.list().await
    }
}
