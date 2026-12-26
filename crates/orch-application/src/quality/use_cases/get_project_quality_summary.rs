//! Get project quality summary use case.

use crate::project::ports::ProjectRepository;
use crate::quality::ports::SessionMetricRepository;
use crate::quality::summarize_metrics::project_summary;
use crate::shared::ports::PortError;
use orch_domain::{ProjectId, ProjectQualitySummary};

/// Aggregates project session metrics.
pub struct GetProjectQualitySummaryQuery {
    /// Registered project id.
    pub project_id: String,
}

/// Project roll-up.
pub struct GetProjectQualitySummaryOutput {
    /// Summary aggregate.
    pub summary: ProjectQualitySummary,
}

/// Builds a project quality summary.
pub struct GetProjectQualitySummaryHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn SessionMetricRepository,
}

impl<'a> GetProjectQualitySummaryHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn SessionMetricRepository,
    ) -> Self {
        Self { projects, repo }
    }

    /// Aggregates metrics for the project.
    pub async fn handle(
        &self,
        query: GetProjectQualitySummaryQuery,
    ) -> Result<GetProjectQualitySummaryOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let items = self.repo.list(&project_id).await?;
        let summary = project_summary(&items);
        Ok(GetProjectQualitySummaryOutput { summary })
    }
}
