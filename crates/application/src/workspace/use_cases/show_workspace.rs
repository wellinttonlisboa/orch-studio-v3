//! Show one workspace.

use std::sync::Arc;

use domain::{Workspace, WorkspaceId};

use crate::shared::ports::PortError;
use crate::workspace::ports::WorkspaceCatalog;

/// Shows one workspace.
pub struct ShowWorkspaceHandler {
    catalog: Arc<dyn WorkspaceCatalog>,
}

impl ShowWorkspaceHandler {
    /// Creates the handler.
    #[must_use]
    pub fn new(catalog: Arc<dyn WorkspaceCatalog>) -> Self {
        Self { catalog }
    }

    /// Loads the workspace.
    pub async fn handle(&self, id: &str) -> Result<Workspace, PortError> {
        let id = WorkspaceId::new(id).map_err(PortError::rejected)?;
        self.catalog
            .find(&id)
            .await?
            .ok_or_else(|| PortError::missing("workspace.not_found", id.as_str()))
    }
}
