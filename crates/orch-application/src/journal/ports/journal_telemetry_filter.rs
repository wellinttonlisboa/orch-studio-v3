//! [`JournalTelemetryFilter`] for aggregation queries.

use orch_domain::UsageWindow;

/// Filters journal rows for telemetry rollups.
#[derive(Debug, Clone)]
/// Filters for journal telemetry aggregation.
pub struct JournalTelemetryFilter {
    /// Optional project scope.
    pub project_id: Option<String>,
    /// Optional agent profile id.
    pub agent_profile_id: Option<String>,
    /// Optional journey stage token.
    pub stage: Option<String>,
    /// Rolling window (`7d` | `14d` | `30d`).
    pub window: UsageWindow,
    /// Anchor instant for the window (unix ms).
    pub now_unix_ms: i64,
}

impl JournalTelemetryFilter {
    /// Minimum `created_at_unix_ms` for the rolling window.
    #[must_use]
    pub fn created_after_unix_ms(&self) -> i64 {
        let day_ms = 86_400_000_i64;
        let span = i64::from(self.window.day_count()) * day_ms;
        self.now_unix_ms.saturating_sub(span)
    }
}
