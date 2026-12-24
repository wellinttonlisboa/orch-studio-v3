//! Record journal output.

use orch_domain::JournalEntry;

/// Saved journal row.
pub struct RecordJournalEntryOutput {
    /// Persisted entry.
    pub entry: JournalEntry,
}
