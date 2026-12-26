//! [`StageAgentError`].

use thiserror::Error;

/// Why a stage has no agent.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StageAgentError {
    /// The picked profile does not exist anymore.
    #[error("agent profile not found: {0}")]
    ProfileNotFound(String),
    /// Nothing was picked and no profile is made for the stage.
    #[error("no agent for the stage")]
    NoAgent,
}
