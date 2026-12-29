//! [`IssueSource`].

use std::collections::BTreeMap;

use super::tracker_address::TrackerAddress;
use crate::board::CardLabelId;

/// Project of the tracker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackedProject {
    /// Its id there.
    pub id: u64,
    /// Its name there.
    pub name: String,
}

/// Where the issues of a project come from. The team shares it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueSource {
    /// Where the tracker answers.
    pub address: TrackerAddress,
    /// Without one, there is nothing to list yet.
    pub project: Option<TrackedProject>,
    /// Label of the card by the name of the type of the issue.
    pub labels: BTreeMap<String, CardLabelId>,
}

impl IssueSource {
    /// Label for the card of an issue, when somebody chose one for its type.
    #[must_use]
    pub fn label_of(&self, kind: &str) -> Option<&CardLabelId> {
        self.labels.get(kind)
    }
}
