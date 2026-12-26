//! [`JournalTelemetrySummary`] rollups for journal filters.

use super::journal_telemetry_bucket::JournalTelemetryBucket;
use crate::provider_usage::UsageWindow;

/// Aggregated journal telemetry for the overview and journal strip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalTelemetrySummary {
    window: UsageWindow,
    by_agent_profile: Vec<JournalTelemetryBucket>,
    by_stage: Vec<JournalTelemetryBucket>,
}

impl JournalTelemetrySummary {
    /// Builds a summary snapshot.
    #[must_use]
    pub fn new(
        window: UsageWindow,
        by_agent_profile: Vec<JournalTelemetryBucket>,
        by_stage: Vec<JournalTelemetryBucket>,
    ) -> Self {
        Self { window, by_agent_profile, by_stage }
    }

    /// Aggregation window for the summary.
    #[must_use]
    pub const fn window(&self) -> UsageWindow {
        self.window
    }

    /// Rollups grouped by agent profile id.
    #[must_use]
    pub fn by_agent_profile(&self) -> &[JournalTelemetryBucket] {
        &self.by_agent_profile
    }

    /// Rollups grouped by card journey stage.
    #[must_use]
    pub fn by_stage(&self) -> &[JournalTelemetryBucket] {
        &self.by_stage
    }
}
