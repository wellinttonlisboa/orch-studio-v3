//! Execute stage hooks output.

use orch_domain::StageHookExecution;

/// Result of running stage hooks.
pub struct ExecuteStageHooksOutput {
    /// Recorded hook executions.
    pub executions: Vec<StageHookExecution>,
}
