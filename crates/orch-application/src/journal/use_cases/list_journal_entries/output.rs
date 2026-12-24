//! List journal entries output.

use orch_domain::JournalEntry;

/// Page of journal rows.
pub struct ListJournalEntriesOutput {
    /// Matching entries.
    pub entries: Vec<JournalEntry>,
    /// Total rows matching filters (before pagination).
    pub total: usize,
}
