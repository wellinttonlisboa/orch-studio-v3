//! Remove additional root use case.

use crate::project::ports::{AdditionalRootRepository, ProjectRepository};
use crate::shared::ports::PortError;
use orch_domain::{AdditionalRootId, ProjectId, ProjectPath};

/// Removes an additional workspace root from a project.
pub struct RemoveAdditionalRootQuery {
    /// Project identifier.
    pub project_id: String,
    /// Root id.
    pub root_id: String,
}

/// `RemoveAdditionalRootHandler` application handler.
pub struct RemoveAdditionalRootHandler<'a> {
    projects: &'a dyn ProjectRepository,
    roots: &'a dyn AdditionalRootRepository,
}

impl<'a> RemoveAdditionalRootHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        roots: &'a dyn AdditionalRootRepository,
    ) -> Self {
        Self { projects, roots }
    }

    /// Runs the use case.
    pub async fn handle(&self, query: RemoveAdditionalRootQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let root_path = ProjectPath::new(project.path().as_str()).map_err(PortError::rejected)?;
        let id = AdditionalRootId::new(query.root_id).map_err(PortError::rejected)?;
        self.roots.remove(&root_path, &id).await
    }
}
