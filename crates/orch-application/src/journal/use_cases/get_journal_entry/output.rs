//! Get journal entry output.

use orch_domain::JournalEntry;

/// Found journal row.
pub struct GetJournalEntryOutput {
    /// Entry aggregate.
    pub entry: JournalEntry,
}
