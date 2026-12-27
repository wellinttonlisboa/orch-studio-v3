//! [`StageAgentError`].

use thiserror::Error;

/// Why a stage has no agent.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StageAgentError {
    /// The picked profile does not exist anymore.
    #[error("agent_profile.not_found: {0}")]
    ProfileNotFound(String),
    /// Nothing was picked and no profile is made for the stage.
    #[error("agent.none_for_stage")]
    NoAgent,
}
