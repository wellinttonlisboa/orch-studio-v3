//! [`GetProjectAgentDefaultsHandler`].

use super::output::GetProjectAgentDefaultsOutput;
use super::query::GetProjectAgentDefaultsQuery;
use crate::project::ports::ProjectRepository;
use crate::settings::ports::ProjectAgentDefaultsRepository;
use crate::shared::ports::PortError;
use orch_domain::ProjectId;

/// Loads agent defaults for a project.
pub struct GetProjectAgentDefaultsHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn ProjectAgentDefaultsRepository,
}

impl<'a> GetProjectAgentDefaultsHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn ProjectAgentDefaultsRepository,
    ) -> Self {
        Self { projects, repo }
    }

    /// Returns defaults after validating the project exists.
    pub async fn handle(
        &self,
        query: GetProjectAgentDefaultsQuery,
    ) -> Result<GetProjectAgentDefaultsOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let defaults = self.repo.load(&project_id).await?;
        Ok(GetProjectAgentDefaultsOutput { defaults })
    }
}
