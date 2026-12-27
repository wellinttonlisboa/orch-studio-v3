//! What happened: journal and metrics.

use super::Runtime;
use super::foundation::Foundation;
use application::journal::ports::JournalEntryRepository;
use application::quality::ports::SessionMetricRepository;
use infrastructure::journal::SqliteJournalEntryRepository;
use infrastructure::quality::SqliteSessionMetricRepository;
use std::sync::Arc;

/// What happened: journal and metrics.
pub(super) struct RecordsPorts {
    pub(super) journal_entries: Arc<dyn JournalEntryRepository>,
    pub(super) session_metrics: Arc<dyn SessionMetricRepository>,
}

impl RecordsPorts {
    pub(super) fn wire(base: &Foundation) -> Self {
        let session_metrics: Arc<dyn SessionMetricRepository> =
            Arc::new(SqliteSessionMetricRepository::new(base.database.clone()));
        let journal_entries: Arc<dyn JournalEntryRepository> =
            Arc::new(SqliteJournalEntryRepository::new(base.database.clone()));
        Self { journal_entries, session_metrics }
    }
}

impl Runtime {
    /// Journal persistence port.
    #[must_use]
    pub fn journal_entries(&self) -> &dyn JournalEntryRepository {
        self.records.journal_entries.as_ref()
    }

    /// Session metrics repository.
    #[must_use]
    pub fn session_metrics(&self) -> &dyn SessionMetricRepository {
        self.records.session_metrics.as_ref()
    }
}
