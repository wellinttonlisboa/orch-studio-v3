//! [`LinkedChangeset`].

use super::ChangesetEntry;

/// Draft PRs of an initiative, in merge order. Nothing merges by itself.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LinkedChangeset {
    entries: Vec<ChangesetEntry>,
}

impl LinkedChangeset {
    /// Empty changeset.
    #[must_use]
    pub fn empty() -> Self {
        Self { entries: Vec::new() }
    }

    /// Replaces the entries, ordered by `order`.
    #[must_use]
    pub fn with_entries(mut entries: Vec<ChangesetEntry>) -> Self {
        entries.sort_by_key(ChangesetEntry::order);
        Self { entries }
    }

    /// Entries in merge order.
    #[must_use]
    pub fn entries(&self) -> &[ChangesetEntry] {
        &self.entries
    }

    /// How many Draft PRs exist.
    #[must_use]
    pub fn draft_count(&self) -> usize {
        self.entries.iter().filter(|entry| entry.pull_request().is_some()).count()
    }
}
