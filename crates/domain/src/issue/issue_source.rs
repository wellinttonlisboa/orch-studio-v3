//! [`IssueSource`].

use std::collections::BTreeMap;

use super::tracker_address::TrackerAddress;
use crate::board::CardType;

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
    /// Type of the card by the name of the type of the issue.
    pub card_types: BTreeMap<String, CardType>,
}

impl IssueSource {
    /// Type of the card of an issue. A type that nobody chose for becomes a feature.
    #[must_use]
    pub fn card_type_of(&self, kind: &str) -> CardType {
        self.card_types.get(kind).copied().unwrap_or_default()
    }
}
