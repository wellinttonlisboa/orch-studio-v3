//! [`JournalListResult`] from repository list reads.

use orch_domain::JournalEntry;

/// Paginated journal query result.
#[derive(Debug, Clone)]
pub struct JournalListResult {
    /// Current page entries.
    pub entries: Vec<JournalEntry>,
    /// Total rows matching filters.
    pub total: usize,
}
