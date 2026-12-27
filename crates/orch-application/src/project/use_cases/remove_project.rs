//! RemoveProject use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::ProjectId;

/// Input for the use case.
pub struct RemoveProjectQuery {
    /// Identifier of the project to unregister.
    pub project_id: String,
}

/// Deletes a registered project.
pub struct RemoveProjectHandler<'a> {
    repository: &'a dyn ProjectRepository,
}

impl<'a> RemoveProjectHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(repository: &'a dyn ProjectRepository) -> Self {
        Self { repository }
    }

    /// Unregisters the project from the workspace index.
    pub async fn handle(&self, query: RemoveProjectQuery) -> Result<(), PortError> {
        let id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        if self.repository.find_by_id(&id).await?.is_none() {
            return Err(PortError::missing("project.not_found", ""));
        }
        self.repository.remove(&id).await
    }
}
