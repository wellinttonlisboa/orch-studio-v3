//! Journal use cases.

pub mod get_journal_entry;
mod get_journal_telemetry_summary;
pub mod list_journal_entries;
pub mod record_journal_entry;
pub use get_journal_telemetry_summary::{
    GetJournalTelemetrySummaryHandler, GetJournalTelemetrySummaryOutput,
    GetJournalTelemetrySummaryQuery,
};
