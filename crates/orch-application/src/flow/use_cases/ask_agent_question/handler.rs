//! [`AskAgentQuestionHandler`].

use orch_domain::{AgentQuestion, AgentQuestionId, CardId, ProjectId};

use super::output::AskAgentQuestionOutput;
use super::query::AskAgentQuestionQuery;
use crate::board::ports::BoardRepository;
use crate::flow::ports::AgentQuestionRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError, domain_unix_ms};
use crate::shared::unique_entity_id::unique_entity_id;

/// Opens a new agent question on a board card.
pub struct AskAgentQuestionHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    questions: &'a dyn AgentQuestionRepository,
    clock: &'a dyn Clock,
}

impl<'a> AskAgentQuestionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        questions: &'a dyn AgentQuestionRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, boards, questions, clock }
    }

    /// Persists a new open question for the card.
    pub async fn handle(
        &self,
        query: AskAgentQuestionQuery,
    ) -> Result<AskAgentQuestionOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        if board.card(&card_id).is_none() {
            return Err(PortError::Validation("card not found".into()));
        }
        let now = domain_unix_ms(self.clock)?;
        let id = AgentQuestionId::new(unique_entity_id("question", now))
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let question =
            AgentQuestion::new_open(id, card_id, query.prompt, query.choices, query.blocking, now)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        self.questions.save(&project_id, &question).await?;
        Ok(AskAgentQuestionOutput { question })
    }
}
