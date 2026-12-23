//! Handler output.

use orch_domain::AgentQuestion;
/// Result payload.
pub struct DismissAgentQuestionOutput {
    /// `question` field.
    pub question: AgentQuestion,
}
