//! [`RecordJournalEntryHandler`].

use super::output::RecordJournalEntryOutput;
use super::query::RecordJournalEntryQuery;
use crate::journal::ports::JournalEntryRepository;
use crate::shared::ports::PortError;

/// Appends a journal row.
pub struct RecordJournalEntryHandler<'a> {
    repo: &'a dyn JournalEntryRepository,
}

impl<'a> RecordJournalEntryHandler<'a> {
    /// Creates a handler backed by `repo`.
    #[must_use]
    pub const fn new(repo: &'a dyn JournalEntryRepository) -> Self {
        Self { repo }
    }

    /// Persists a new journal row.
    pub async fn handle(
        &self,
        query: RecordJournalEntryQuery,
    ) -> Result<RecordJournalEntryOutput, PortError> {
        let entry = self.repo.record(query.record).await?;
        Ok(RecordJournalEntryOutput { entry })
    }
}
