//! [`AnswerAgentQuestionHandler`].

use orch_domain::{AgentQuestionId, ProjectId};

use super::output::AnswerAgentQuestionOutput;
use super::query::AnswerAgentQuestionQuery;
use crate::flow::ports::AgentQuestionRepository;
use crate::shared::ports::{Clock, PortError, domain_unix_ms};

/// Records an answer on an open agent question.
pub struct AnswerAgentQuestionHandler<'a> {
    questions: &'a dyn AgentQuestionRepository,
    clock: &'a dyn Clock,
}

impl<'a> AnswerAgentQuestionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(questions: &'a dyn AgentQuestionRepository, clock: &'a dyn Clock) -> Self {
        Self { questions, clock }
    }

    /// Applies the chosen answer and saves the question.
    pub async fn handle(
        &self,
        query: AnswerAgentQuestionQuery,
    ) -> Result<AnswerAgentQuestionOutput, PortError> {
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
        question
            .answer_with(query.answer, now)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.questions.save(&project_id, &question).await?;
        Ok(AnswerAgentQuestionOutput { question })
    }
}
