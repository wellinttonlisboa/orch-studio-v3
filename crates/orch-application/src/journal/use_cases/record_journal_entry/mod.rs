//! Record journal entry use case.

mod handler;
mod journal_write_deps;
mod output;
mod query;

pub use handler::{RecordJournalEntryHandler, record_with_redaction};
pub use journal_write_deps::JournalWriteDeps;
pub use output::RecordJournalEntryOutput;
pub use query::RecordJournalEntryQuery;
