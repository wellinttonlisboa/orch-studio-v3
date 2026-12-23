//! Outbound read model.

use orch_domain::HookInstallReport;

/// Hook removal report for the project.
pub struct RemoveAgentHooksOutput {
    /// Per-agent removal results.
    pub report: HookInstallReport,
}
