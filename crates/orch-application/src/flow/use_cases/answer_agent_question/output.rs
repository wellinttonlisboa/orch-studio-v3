//! Handler output.

use orch_domain::AgentQuestion;

/// Updated agent question.
pub struct AnswerAgentQuestionOutput {
    /// Question after the answer was applied.
    pub question: AgentQuestion,
}
