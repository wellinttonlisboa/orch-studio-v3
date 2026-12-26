//! [`GetJournalTelemetrySummaryQuery`].

use orch_domain::UsageWindow;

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
