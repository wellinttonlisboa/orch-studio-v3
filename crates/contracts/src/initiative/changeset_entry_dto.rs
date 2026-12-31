//! Linked changeset entry on the wire.

use domain::ChangesetEntry;
use serde::{Deserialize, Serialize};
use specta::Type;

/// One Draft PR of the linked changeset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChangesetEntryDto {
    /// Merge order.
    pub order: u32,
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: Option<String>,
    /// Title.
    pub title: String,
    /// Draft PR label.
    pub pull_request: Option<String>,
    /// Checks token.
    pub checks: String,
    /// Lines added.
    pub additions: u32,
    /// Lines removed.
    pub deletions: u32,
    /// Previous Draft PR that must merge first.
    pub merge_after: Option<String>,
}

impl From<&ChangesetEntry> for ChangesetEntryDto {
    fn from(value: &ChangesetEntry) -> Self {
        Self {
            order: value.order(),
            project_id: value.project_id().to_owned(),
            card_id: value.card_id().map(str::to_owned),
            title: value.title().to_owned(),
            pull_request: value.pull_request().map(str::to_owned),
            checks: value.checks().to_owned(),
            additions: value.additions(),
            deletions: value.deletions(),
            merge_after: value.merge_after().map(str::to_owned),
        }
    }
}
