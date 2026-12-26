//! List session metrics use case.

use crate::project::ports::ProjectRepository;
use crate::quality::ports::SessionMetricRepository;
use crate::shared::ports::PortError;
use orch_domain::{ProjectId, SessionMetricRecord};

/// Lists session metrics for a project.
pub struct ListSessionMetricsQuery {
    /// Registered project id.
    pub project_id: String,
}

/// Metrics list.
pub struct ListSessionMetricsOutput {
    /// Metrics oldest-first.
    pub items: Vec<SessionMetricRecord>,
}

/// Lists session metrics for a project.
pub struct ListSessionMetricsHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn SessionMetricRepository,
}

impl<'a> ListSessionMetricsHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn SessionMetricRepository,
    ) -> Self {
        Self { projects, repo }
    }

    /// Returns metrics after validating the project.
    pub async fn handle(
        &self,
        query: ListSessionMetricsQuery,
    ) -> Result<ListSessionMetricsOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let items = self.repo.list(&project_id).await?;
        Ok(ListSessionMetricsOutput { items })
    }
}
