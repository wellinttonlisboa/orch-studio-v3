//! Handler output.

use orch_domain::AgentQuestion;
/// Result payload.
pub struct ListAgentQuestionsOutput {
    /// `questions` field.
    pub questions: Vec<AgentQuestion>,
}
