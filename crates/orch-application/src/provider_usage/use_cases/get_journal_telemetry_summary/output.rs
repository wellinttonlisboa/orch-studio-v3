//! [`GetJournalTelemetrySummaryOutput`].

use orch_domain::JournalTelemetrySummary;

/// Telemetry rollup result.
#[derive(Debug, Clone)]
pub struct GetJournalTelemetrySummaryOutput {
    /// `summary` input.
    pub summary: JournalTelemetrySummary,
}
