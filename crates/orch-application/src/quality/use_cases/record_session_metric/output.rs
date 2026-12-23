//! Query output for a recorded session metric.

use orch_domain::SessionMetricRecord;

/// Record result.
pub struct RecordSessionMetricOutput {
    /// Persisted metric row.
    pub item: SessionMetricRecord,
}
