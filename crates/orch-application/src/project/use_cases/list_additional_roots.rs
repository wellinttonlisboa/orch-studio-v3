//! List additional roots use case.

use crate::project::ports::{AdditionalRootRepository, ProjectRepository};
use crate::shared::ports::PortError;
use orch_domain::{AdditionalRoot, ProjectId, ProjectPath};

/// Lists additional workspace roots for a project.
pub struct ListAdditionalRootsQuery {
    /// Project identifier.
    pub project_id: String,
}

/// All additional roots configured on the project.
pub struct ListAdditionalRootsOutput {
    /// Roots.
    pub roots: Vec<AdditionalRoot>,
}

/// `ListAdditionalRootsHandler` application handler.
pub struct ListAdditionalRootsHandler<'a> {
    projects: &'a dyn ProjectRepository,
    roots: &'a dyn AdditionalRootRepository,
}

impl<'a> ListAdditionalRootsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        roots: &'a dyn AdditionalRootRepository,
    ) -> Self {
        Self { projects, roots }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: ListAdditionalRootsQuery,
    ) -> Result<ListAdditionalRootsOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".into()))?;
        let root = ProjectPath::new(project.path().as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let items = self.roots.list(&root).await?;
        Ok(ListAdditionalRootsOutput { roots: items })
    }
}
