//! [`JournalListResult`] from repository list reads.

use domain::JournalEntry;

/// Paginated journal query result.
#[derive(Debug, Clone)]
pub struct JournalListResult {
    /// Current page entries.
    pub entries: Vec<JournalEntry>,
    /// Total rows matching filters.
    pub total: usize,
}
