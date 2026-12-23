//! Inbound query.

/// Input for the use case.
pub struct ListAgentQuestionsQuery {
    /// `project_id` field.
    pub project_id: String,
    /// `card_id` field.
    pub card_id: Option<String>,
}
