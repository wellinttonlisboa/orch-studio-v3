//! Set active project use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use orch_domain::{Project, ProjectId};

/// Command to mark a project as recently opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetActiveProjectQuery {
    /// Registry project id.
    pub project_id: String,
}

/// Project with an updated `last_opened_at` timestamp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetActiveProjectOutput {
    /// Saved project.
    pub project: Project,
}

/// Updates catalog metadata when a project becomes active.
pub struct SetActiveProjectHandler<'a> {
    repository: &'a dyn ProjectRepository,
    clock: &'a dyn Clock,
}

impl<'a> SetActiveProjectHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(repository: &'a dyn ProjectRepository, clock: &'a dyn Clock) -> Self {
        Self { repository, clock }
    }

    /// Stamps `last_opened_at` and persists the project.
    pub async fn handle(
        &self,
        query: SetActiveProjectQuery,
    ) -> Result<SetActiveProjectOutput, PortError> {
        let id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let Some(project) = self.repository.find_by_id(&id).await? else {
            return Err(PortError::Validation("project not found".to_owned()));
        };
        let timestamp = self.clock.now_rfc3339();
        let catalog = project.catalog().clone().with_last_opened_at(timestamp);
        let updated = project.with_catalog(catalog);
        self.repository.save(&updated).await?;
        Ok(SetActiveProjectOutput { project: updated })
    }
}
