//! Query output for session metrics list.

use orch_domain::SessionMetricRecord;

/// Metrics list.
pub struct ListSessionMetricsOutput {
    /// Metrics oldest-first.
    pub items: Vec<SessionMetricRecord>,
}
