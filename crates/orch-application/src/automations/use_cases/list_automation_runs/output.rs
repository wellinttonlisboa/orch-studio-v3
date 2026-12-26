//! [`ListAutomationRunsOutput`].

use orch_domain::AutomationRun;

/// Listed automation runs.
#[derive(Debug, Clone)]
pub struct ListAutomationRunsOutput {
    /// Matching history rows, newest first.
    pub runs: Vec<AutomationRun>,
}
