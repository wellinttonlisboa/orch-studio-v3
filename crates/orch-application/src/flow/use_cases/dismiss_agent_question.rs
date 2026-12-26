//! DismissAgentQuestionHandler use case.

use crate::flow::ports::AgentQuestionRepository;
use crate::shared::ports::{Clock, PortError, domain_unix_ms};
use orch_domain::{AgentQuestion, AgentQuestionId, ProjectId};

/// Input for the use case.
pub struct DismissAgentQuestionQuery {
    /// `project_id` field.
    pub project_id: String,
    /// `question_id` field.
    pub question_id: String,
}

/// Result payload.
pub struct DismissAgentQuestionOutput {
    /// `question` field.
    pub question: AgentQuestion,
}

/// Dismisses an open agent question without answering.
pub struct DismissAgentQuestionHandler<'a> {
    questions: &'a dyn AgentQuestionRepository,
    clock: &'a dyn Clock,
}

impl<'a> DismissAgentQuestionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(questions: &'a dyn AgentQuestionRepository, clock: &'a dyn Clock) -> Self {
        Self { questions, clock }
    }

    /// Marks the question dismissed and persists it.
    pub async fn handle(
        &self,
        query: DismissAgentQuestionQuery,
    ) -> Result<DismissAgentQuestionOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let question_id = AgentQuestionId::new(query.question_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let mut question = self
            .questions
            .find_by_id(&project_id, &question_id)
            .await?
            .ok_or_else(|| PortError::Validation("question not found".into()))?;
        let now = domain_unix_ms(self.clock)?;
        question.dismiss(now).map_err(|e| PortError::Validation(e.to_string()))?;
        self.questions.save(&project_id, &question).await?;
        Ok(DismissAgentQuestionOutput { question })
    }
}
