//! [`IssueTracker`].

use std::fmt;

use domain::{Issue, IssueFilters, IssueSearch, IssueSummary, TrackedProject, TrackerAddress};

use crate::shared::ports::PortError;

/// Where to ask, and as whom.
#[derive(Clone)]
pub struct TrackerAccess {
    /// Where the tracker answers.
    pub address: TrackerAddress,
    /// Key of the person.
    pub key: String,
}

impl fmt::Debug for TrackerAccess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TrackerAccess")
            .field("address", &self.address)
            .field("key", &"[REDACTED]")
            .finish()
    }
}

/// Who a key belongs to, and what that person can open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackerAccount {
    /// Name of the person.
    pub person: String,
    /// Projects, by name.
    pub projects: Vec<TrackedProject>,
}

/// Part of a list of issues.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssuePage {
    /// The ones changed last come first.
    pub issues: Vec<IssueSummary>,
    /// How many there are in all pages.
    pub total: u64,
    /// How many fit in a page.
    pub page_size: u32,
}

/// Reads a tracker. It never writes there.
#[async_trait::async_trait]
pub trait IssueTracker: Send + Sync {
    /// Whose key it is.
    async fn account(&self, access: &TrackerAccess) -> Result<TrackerAccount, PortError>;

    /// What the issues of a project can be narrowed by.
    async fn filters(
        &self,
        access: &TrackerAccess,
        project: u64,
    ) -> Result<IssueFilters, PortError>;

    /// Issues of a project.
    async fn search(
        &self,
        access: &TrackerAccess,
        project: u64,
        search: &IssueSearch,
    ) -> Result<IssuePage, PortError>;

    /// A whole issue.
    async fn read(&self, access: &TrackerAccess, number: u64) -> Result<Issue, PortError>;
}
