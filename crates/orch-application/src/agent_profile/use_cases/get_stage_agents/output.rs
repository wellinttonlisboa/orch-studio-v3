//! [`GetStageAgentsOutput`].

use orch_domain::{CardStage, StageAgent, StageAgentError, StageAgents};

/// What was picked in the scope and the agent each stage ends up with.
#[derive(Debug, Clone)]
pub struct GetStageAgentsOutput {
    /// Picks of the scope.
    pub picked: StageAgents,
    /// Agent of every stage with work to do, in order.
    pub agents: Vec<(CardStage, Result<StageAgent, StageAgentError>)>,
}
