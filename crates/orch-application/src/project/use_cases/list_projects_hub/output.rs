//! Output for hub listing.

use orch_domain::ProjectHubEntry;

/// Enriched project rows for the hub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListProjectsHubOutput {
    /// Hub entries in repository order.
    pub entries: Vec<ProjectHubEntry>,
}
