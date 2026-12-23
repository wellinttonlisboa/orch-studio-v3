use orch_domain::{CardId, ProjectId};

use super::output::ListAgentQuestionsOutput;
use super::query::ListAgentQuestionsQuery;
use crate::flow::ports::AgentQuestionRepository;
use crate::shared::ports::PortError;

pub struct ListAgentQuestionsHandler<'a> {
    questions: &'a dyn AgentQuestionRepository,
}

impl<'a> ListAgentQuestionsHandler<'a> {
    #[must_use]
    pub const fn new(questions: &'a dyn AgentQuestionRepository) -> Self {
        Self { questions }
    }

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
