//! Query output for global session metrics.

use orch_domain::SessionMetricRecord;

/// All session metrics in the workspace.
pub struct ListGlobalSessionMetricsOutput {
    /// Metrics from every registered project.
    pub items: Vec<SessionMetricRecord>,
}
