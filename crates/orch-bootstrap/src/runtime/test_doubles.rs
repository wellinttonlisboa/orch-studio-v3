//! [`TestDoubles`].

use std::sync::Arc;

use orch_application::board::ports::{AgentRunExecutor, CardReviewChecksRunner};
use orch_application::stage_hook::ports::StageHookRunnerPort;
use orch_application::verification::ports::VerificationRunnerPort;
use orch_infrastructure::agent::AgentCommands;

/// Stand-ins that integration tests put in place of the adapters that start programs.
#[doc(hidden)]
#[derive(Clone, Default)]
pub struct TestDoubles {
    /// Runs the checks of a guided review.
    pub review_checks: Option<Arc<dyn CardReviewChecksRunner>>,
    /// Runs the commands of verification gates.
    pub verification_runner: Option<Arc<dyn VerificationRunnerPort>>,
    /// Runs the commands of stage hooks.
    pub stage_hook_runner: Option<Arc<dyn StageHookRunnerPort>>,
    /// Runs agents on cards.
    pub agent_run_executor: Option<Arc<dyn AgentRunExecutor>>,
    /// Commands started instead of the agent CLIs.
    pub agent_commands: Option<Arc<dyn AgentCommands>>,
}
