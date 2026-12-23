//! Handler output.

use orch_domain::RuleSyncReport;

/// Result of steering file sync.
pub struct SyncAgentRulesOutput {
    /// Aggregated report.
    pub report: RuleSyncReport,
}
