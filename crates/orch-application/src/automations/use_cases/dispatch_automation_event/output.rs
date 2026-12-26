//! [`DispatchAutomationEventOutput`].

use orch_domain::AutomationRun;

/// Automation runs recorded for every trigger that matched the event.
#[derive(Debug, Clone)]
pub struct DispatchAutomationEventOutput {
    /// History rows produced by this dispatch.
    pub runs: Vec<AutomationRun>,
}
