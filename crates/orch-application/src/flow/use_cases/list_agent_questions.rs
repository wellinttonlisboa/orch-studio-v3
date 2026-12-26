//! ListAgentQuestionsHandler use case.

use crate::flow::ports::AgentQuestionRepository;
use crate::shared::ports::PortError;
use orch_domain::{AgentQuestion, CardId, ProjectId};

/// Input for the use case.
pub struct ListAgentQuestionsQuery {
    /// `project_id` field.
    pub project_id: String,
    /// `card_id` field.
    pub card_id: Option<String>,
}

/// Result payload.
pub struct ListAgentQuestionsOutput {
    /// `questions` field.
    pub questions: Vec<AgentQuestion>,
}

/// Lists agent questions for a project, optionally filtered by card.
pub struct ListAgentQuestionsHandler<'a> {
    questions: &'a dyn AgentQuestionRepository,
}

impl<'a> ListAgentQuestionsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(questions: &'a dyn AgentQuestionRepository) -> Self {
        Self { questions }
    }

    /// Loads questions from the repository.
    pub async fn handle(
        &self,
        query: ListAgentQuestionsQuery,
    ) -> Result<ListAgentQuestionsOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut questions = self.questions.list(&project_id).await?;
        if let Some(card_id) = query.card_id {
            let card_id = CardId::new(card_id).map_err(|e| PortError::Validation(e.to_string()))?;
            questions.retain(|q| q.card_id() == &card_id);
        }
        Ok(ListAgentQuestionsOutput { questions })
    }
}
