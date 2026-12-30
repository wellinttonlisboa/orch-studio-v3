//! Update workspace membership.

use std::sync::Arc;

use domain::{Workspace, WorkspaceId, WorkspaceName};

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::workspace::ports::WorkspaceCatalog;

/// Changes the name or the members of a workspace.
pub struct UpdateWorkspaceQuery {
    /// Workspace id.
    pub id: String,
    /// New name. Empty keeps the current name.
    pub name: String,
    /// Member project ids.
    pub project_ids: Vec<String>,
}

/// Updates a workspace.
pub struct UpdateWorkspaceHandler {
    catalog: Arc<dyn WorkspaceCatalog>,
    projects: Arc<dyn ProjectRepository>,
}

impl UpdateWorkspaceHandler {
    /// Creates the handler.
    #[must_use]
    pub fn new(catalog: Arc<dyn WorkspaceCatalog>, projects: Arc<dyn ProjectRepository>) -> Self {
        Self { catalog, projects }
    }

    /// Updates the workspace.
    pub async fn handle(&self, query: UpdateWorkspaceQuery) -> Result<Workspace, PortError> {
        let id = WorkspaceId::new(query.id).map_err(PortError::rejected)?;
        let current = self
            .catalog
            .find(&id)
            .await?
            .ok_or_else(|| PortError::missing("workspace.not_found", id.as_str()))?;
        for project_id in &query.project_ids {
            let parsed = domain::ProjectId::new(project_id).map_err(PortError::rejected)?;
            if self.projects.find_by_id(&parsed).await?.is_none() {
                return Err(PortError::missing("project.not_found", project_id));
            }
        }
        let named = if query.name.trim().is_empty() {
            current
        } else {
            current.renamed(WorkspaceName::new(query.name).map_err(PortError::rejected)?)
        };
        let workspace = named.with_members(query.project_ids).map_err(PortError::rejected)?;
        self.catalog.save(&workspace).await?;
        Ok(workspace)
    }
}
