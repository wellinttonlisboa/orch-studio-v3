//! [`ListGlobalSessionMetricsHandler`].

use super::output::ListGlobalSessionMetricsOutput;
use super::query::ListGlobalSessionMetricsQuery;
use crate::project::ports::ProjectRepository;
use crate::quality::ports::SessionMetricRepository;
use crate::shared::ports::PortError;

/// Lists session metrics from every registered project.
pub struct ListGlobalSessionMetricsHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn SessionMetricRepository,
}

impl<'a> ListGlobalSessionMetricsHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn SessionMetricRepository,
    ) -> Self {
        Self { projects, repo }
    }

    /// Returns concatenated metric rows.
    pub async fn handle(
        &self,
        _query: ListGlobalSessionMetricsQuery,
    ) -> Result<ListGlobalSessionMetricsOutput, PortError> {
        let mut items = Vec::new();
        for project in self.projects.list().await? {
            let mut rows = self.repo.list(project.id()).await?;
            items.append(&mut rows);
        }
        Ok(ListGlobalSessionMetricsOutput { items })
    }
}
