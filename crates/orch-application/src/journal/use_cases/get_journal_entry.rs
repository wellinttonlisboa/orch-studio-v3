//! Get journal entry use case.

use crate::journal::ports::JournalEntryRepository;
use crate::shared::ports::PortError;
use orch_domain::{JournalEntry, JournalEntryId};

/// Loads a journal row by id.
pub struct GetJournalEntryQuery {
    /// Entry id token.
    pub entry_id: String,
}

/// Found journal row.
pub struct GetJournalEntryOutput {
    /// Entry aggregate.
    pub entry: JournalEntry,
}

/// Fetches a journal row.
pub struct GetJournalEntryHandler<'a> {
    repo: &'a dyn JournalEntryRepository,
}

impl<'a> GetJournalEntryHandler<'a> {
    /// Creates a handler backed by `repo`.
    #[must_use]
    pub const fn new(repo: &'a dyn JournalEntryRepository) -> Self {
        Self { repo }
    }

    /// Loads one journal entry or returns not found.
    pub async fn handle(
        &self,
        query: GetJournalEntryQuery,
    ) -> Result<GetJournalEntryOutput, PortError> {
        let id = JournalEntryId::new(query.entry_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let entry = self
            .repo
            .get(&id)
            .await?
            .ok_or_else(|| PortError::NotFound("journal entry not found".into()))?;
        Ok(GetJournalEntryOutput { entry })
    }
}
