//! [`JournalEntryRepository`] outbound port.

use async_trait::async_trait;
use domain::{JournalEntry, JournalEntryId, JournalEntryRecord, JournalTelemetrySummary};

use super::journal_list_criteria::JournalListCriteria;
use super::journal_list_result::JournalListResult;
use super::journal_telemetry_filter::JournalTelemetryFilter;
use crate::shared::ports::PortError;

/// Persisted journal storage.
#[async_trait]
pub trait JournalEntryRepository: Send + Sync {
    /// Inserts a journal row.
    async fn record(&self, record: JournalEntryRecord) -> Result<JournalEntry, PortError>;

    /// Fetches one row.
    async fn get(&self, id: &JournalEntryId) -> Result<Option<JournalEntry>, PortError>;

    /// Lists rows matching criteria.
    async fn list(&self, criteria: &JournalListCriteria) -> Result<JournalListResult, PortError>;

    /// Aggregates per-agent-profile and per-stage telemetry.
    async fn summarize_telemetry(
        &self,
        filter: &JournalTelemetryFilter,
    ) -> Result<JournalTelemetrySummary, PortError>;
}
