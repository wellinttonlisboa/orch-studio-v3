//! [`ListIssueFiltersHandler`].

use domain::{IssueFilters, ProjectId};

use crate::issue::ports::IssueTracker;
use crate::issue::services::TrackerKeys;
use crate::shared::ports::PortError;

/// Tells what the issues of a project can be narrowed by.
pub struct ListIssueFiltersHandler<'a> {
    keys: TrackerKeys<'a>,
    tracker: &'a dyn IssueTracker,
}

impl<'a> ListIssueFiltersHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(keys: TrackerKeys<'a>, tracker: &'a dyn IssueTracker) -> Self {
        Self { keys, tracker }
    }

    /// Runs the use case.
    pub async fn handle(&self, project_id: &str) -> Result<IssueFilters, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let (access, _, project) = self.keys.project(&project_id).await?;
        self.tracker.filters(&access, project.id).await
    }
}
