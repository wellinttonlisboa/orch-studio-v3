//! Inbound query.

/// Input for the use case.
pub struct DismissAgentQuestionQuery {
    /// `project_id` field.
    pub project_id: String,
    /// `question_id` field.
    pub question_id: String,
}
