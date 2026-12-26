//! List card stage hook executions output.

use orch_domain::StageHookExecution;

/// Hook executions for a card.
pub struct ListCardStageHookExecutionsOutput {
    /// Matching execution records.
    pub executions: Vec<StageHookExecution>,
}
