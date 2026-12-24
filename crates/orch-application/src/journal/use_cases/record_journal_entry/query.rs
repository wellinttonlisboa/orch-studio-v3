//! Record journal query.

use orch_domain::JournalEntryRecord;

/// Persists a journal row.
pub struct RecordJournalEntryQuery {
    /// Domain record payload.
    pub record: JournalEntryRecord,
}
