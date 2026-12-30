//! Create a workspace.

use std::sync::Arc;

use domain::{Workspace, WorkspaceId, WorkspaceName};

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::workspace::ports::WorkspaceCatalog;

/// Creates a workspace.
pub struct CreateWorkspaceQuery {
    /// Display name.
    pub name: String,
    /// Optional id. Empty uses the name.
    pub id: String,
    /// Member project ids.
    pub project_ids: Vec<String>,
}

/// Creates a workspace and checks that every member is a registered project.
pub struct CreateWorkspaceHandler {
    catalog: Arc<dyn WorkspaceCatalog>,
    projects: Arc<dyn ProjectRepository>,
}

impl CreateWorkspaceHandler {
    /// Creates the handler.
    #[must_use]
    pub fn new(catalog: Arc<dyn WorkspaceCatalog>, projects: Arc<dyn ProjectRepository>) -> Self {
        Self { catalog, projects }
    }

    /// Creates the workspace.
    pub async fn handle(&self, query: CreateWorkspaceQuery) -> Result<Workspace, PortError> {
        let name = WorkspaceName::new(query.name).map_err(PortError::rejected)?;
        let id = if query.id.trim().is_empty() {
            WorkspaceId::from_name(name.as_str()).map_err(PortError::rejected)?
        } else {
            WorkspaceId::new(query.id).map_err(PortError::rejected)?
        };
        if self.catalog.find(&id).await?.is_some() {
            return Err(PortError::invalid("workspace.id_taken", id.as_str()));
        }
        for project_id in &query.project_ids {
            let parsed = domain::ProjectId::new(project_id).map_err(PortError::rejected)?;
            if self.projects.find_by_id(&parsed).await?.is_none() {
                return Err(PortError::missing("project.not_found", project_id));
            }
        }
        let workspace =
            Workspace::new(id, name, query.project_ids).map_err(PortError::rejected)?;
        self.catalog.save(&workspace).await?;
        Ok(workspace)
    }
}
