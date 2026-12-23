//! Outbound read model.

use orch_domain::HookInstallReport;

/// Hook install report for the project.
pub struct InstallAgentHooksOutput {
    /// Per-agent install results.
    pub report: HookInstallReport,
}
