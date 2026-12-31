//! Issues of a tracker.

use super::Runtime;
use super::foundation::Foundation;
use super::project::ProjectPorts;
use super::test_doubles::TestDoubles;
use application::issue::ports::{CardIssueRepository, IssueSourceRepository, IssueTracker};
use application::issue::services::TrackerKeys;
use application::shared::ports::PortError;
use infrastructure::issue::{FileIssueSourceRepository, RedmineTracker, SharedCardIssueRepository};
use std::sync::Arc;

/// Issues of a tracker.
pub(super) struct IssuePorts {
    sources: Arc<dyn IssueSourceRepository>,
    pub(super) card_issues: Arc<dyn CardIssueRepository>,
    tracker: Arc<dyn IssueTracker>,
}

impl IssuePorts {
    pub(super) fn wire(
        base: &Foundation,
        project: &ProjectPorts,
        doubles: &TestDoubles,
    ) -> Result<Self, PortError> {
        let (files, database) = (project.files.clone(), base.database.clone());
        let tracker: Arc<dyn IssueTracker> = match &doubles.issue_tracker {
            Some(own) => Arc::clone(own),
            None => Arc::new(RedmineTracker::new()?),
        };
        Ok(Self {
            sources: Arc::new(FileIssueSourceRepository::new(files.clone(), database.clone())),
            card_issues: Arc::new(SharedCardIssueRepository::new(files, database)),
            tracker,
        })
    }
}

impl Runtime {
    /// Where the issues of each project come from.
    #[must_use]
    pub fn issue_sources(&self) -> &dyn IssueSourceRepository {
        self.issue.sources.as_ref()
    }

    /// Issue of each card.
    #[must_use]
    pub fn card_issues(&self) -> &dyn CardIssueRepository {
        self.issue.card_issues.as_ref()
    }

    /// Reader of the tracker.
    #[must_use]
    pub fn issue_tracker(&self) -> &dyn IssueTracker {
        self.issue.tracker.as_ref()
    }

    /// Keys of the person for the trackers.
    #[must_use]
    pub fn tracker_keys(&self) -> TrackerKeys<'_> {
        TrackerKeys::new(self.issue_sources(), self.secret_store(), self.secret_metadata())
    }
}
