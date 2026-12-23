//! Inbound query.

use orch_domain::AgentQuestionChoice;

/// Input for the use case.
pub struct AskAgentQuestionQuery {
    /// Registered project id.
    pub project_id: String,
    /// Target board card id.
    pub card_id: String,
    /// Question text shown to the operator.
    pub prompt: String,
    /// Selectable answers when applicable.
    pub choices: Vec<AgentQuestionChoice>,
    /// Whether flow gates should block until answered.
    pub blocking: bool,
}
