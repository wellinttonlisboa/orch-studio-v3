//! [`ListAutomationRunsOutput`].

use orch_domain::AutomationRun;

#[derive(Debug, Clone)]
pub struct ListAutomationRunsOutput {
    pub runs: Vec<AutomationRun>,
}
