//! [`GetJournalTelemetrySummaryHandler`].

use crate::journal::ports::{JournalEntryRepository, JournalTelemetryFilter};
use crate::shared::ports::PortError;
use orch_domain::{JournalTelemetrySummary, UsageWindow};

/// Journal telemetry rollup request.
#[derive(Debug, Clone)]
pub struct GetJournalTelemetrySummaryQuery {
    /// `project_id` input.
    pub project_id: Option<String>,
    /// `agent_profile_id` input.
    pub agent_profile_id: Option<String>,
    /// `stage` input.
    pub stage: Option<String>,
    /// `window` input.
    pub window: UsageWindow,
    /// `now_unix_ms` input.
    pub now_unix_ms: i64,
}

/// Telemetry rollup result.
#[derive(Debug, Clone)]
pub struct GetJournalTelemetrySummaryOutput {
    /// `summary` input.
    pub summary: JournalTelemetrySummary,
}

/// Aggregates journal telemetry by agent profile and stage.
pub struct GetJournalTelemetrySummaryHandler<'a> {
    journal: &'a dyn JournalEntryRepository,
}

impl<'a> GetJournalTelemetrySummaryHandler<'a> {
    /// Creates the handler.
    pub const fn new(journal: &'a dyn JournalEntryRepository) -> Self {
        Self { journal }
    }

    /// Returns rollups for the requested window.
    pub async fn handle(
        &self,
        query: GetJournalTelemetrySummaryQuery,
    ) -> Result<GetJournalTelemetrySummaryOutput, PortError> {
        let filter = JournalTelemetryFilter {
            project_id: query.project_id,
            agent_profile_id: query.agent_profile_id,
            stage: query.stage,
            window: query.window,
            now_unix_ms: query.now_unix_ms,
        };
        let summary = self.journal.summarize_telemetry(&filter).await?;
        Ok(GetJournalTelemetrySummaryOutput { summary })
    }
}
