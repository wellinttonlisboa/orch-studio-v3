//! [`GetTrackerAccountHandler`].

use domain::ProjectId;

use crate::issue::ports::{IssueTracker, TrackerAccount};
use crate::issue::services::TrackerKeys;
use crate::shared::ports::PortError;

/// Tells whose key this computer has, and which projects it opens.
pub struct GetTrackerAccountHandler<'a> {
    keys: TrackerKeys<'a>,
    tracker: &'a dyn IssueTracker,
}

impl<'a> GetTrackerAccountHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(keys: TrackerKeys<'a>, tracker: &'a dyn IssueTracker) -> Self {
        Self { keys, tracker }
    }

    /// Runs the use case.
    pub async fn handle(&self, project_id: &str) -> Result<TrackerAccount, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let source = self.keys.source(&project_id).await?;
        self.tracker.account(&self.keys.access(&source.address).await?).await
    }
}
