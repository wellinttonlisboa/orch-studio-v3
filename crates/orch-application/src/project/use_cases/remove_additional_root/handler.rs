#![allow(missing_docs)]
use orch_domain::{AdditionalRootId, ProjectId, ProjectPath};

use super::query::RemoveAdditionalRootQuery;
use crate::project::ports::{AdditionalRootRepository, ProjectRepository};
use crate::shared::ports::PortError;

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
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".into()))?;
        let root_path = ProjectPath::new(project.path().as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let id = AdditionalRootId::new(query.root_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.roots.remove(&root_path, &id).await
    }
}
