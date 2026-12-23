//! Handler output.

use orch_domain::AgentQuestion;

/// Persisted agent question.
pub struct AskAgentQuestionOutput {
    /// Created question record.
    pub question: AgentQuestion,
}
