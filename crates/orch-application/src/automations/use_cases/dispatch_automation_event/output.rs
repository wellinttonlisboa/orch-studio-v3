//! [`DispatchAutomationEventOutput`].

use orch_domain::AutomationRun;

#[derive(Debug, Clone)]
pub struct DispatchAutomationEventOutput {
    pub runs: Vec<AutomationRun>,
}
