//! [`ExecuteAutomationActionOutput`].

use orch_domain::AutomationRun;

/// Persisted run after executing an action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecuteAutomationActionOutput {
    /// Recorded history row.
    pub run: AutomationRun,
}
