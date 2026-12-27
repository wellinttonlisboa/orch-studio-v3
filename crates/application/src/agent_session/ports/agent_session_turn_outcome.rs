//! Outcome of one agent session provider turn.

/// Result of [`super::AgentSessionTurnRunner::run_turn`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentSessionTurnOutcome {
    /// Assistant text from the provider CLI.
    AssistantMessage(String),
    /// Turn was stopped before the provider finished.
    Stopped,
}
