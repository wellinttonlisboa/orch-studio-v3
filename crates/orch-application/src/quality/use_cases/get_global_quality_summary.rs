//! Get global quality summary use case.

use crate::project::ports::ProjectRepository;
use crate::quality::ports::SessionMetricRepository;
use crate::quality::summarize_metrics::project_summary;
use crate::shared::ports::PortError;
use orch_domain::ProjectQualitySummary;

/// Aggregates quality metrics across all projects.
pub struct GetGlobalQualitySummaryQuery;

/// Cross-project quality summary.
pub struct GetGlobalQualitySummaryOutput {
    /// Summary aggregate.
    pub summary: ProjectQualitySummary,
}

/// Builds a workspace-wide quality summary.
pub struct GetGlobalQualitySummaryHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn SessionMetricRepository,
}

impl<'a> GetGlobalQualitySummaryHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn SessionMetricRepository,
    ) -> Self {
        Self { projects, repo }
    }

    /// Aggregates metrics from every registered project.
    pub async fn handle(
        &self,
        _query: GetGlobalQualitySummaryQuery,
    ) -> Result<GetGlobalQualitySummaryOutput, PortError> {
        let mut all = Vec::new();
        for project in self.projects.list().await? {
            let mut items = self.repo.list(project.id()).await?;
            all.append(&mut items);
        }
        let summary = project_summary(&all);
        Ok(GetGlobalQualitySummaryOutput { summary })
    }
}
