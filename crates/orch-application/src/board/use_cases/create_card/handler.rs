//! [`CreateCardHandler`].

use orch_domain::{Card, CardId, ProjectId};

use super::output::CreateCardOutput;
use super::query::CreateCardQuery;
use crate::board::ports::BoardRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};

/// Adds a card to the project board.
pub struct CreateCardHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    clock: &'a dyn Clock,
}

impl<'a> CreateCardHandler<'a> {
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, boards, clock }
    }

    pub async fn handle(&self, query: CreateCardQuery) -> Result<CreateCardOutput, PortError> {
        let id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&id).await?.is_none() {
            return Err(PortError::Validation("project not found".to_owned()));
        }
        let card_id = CardId::new(format!("card-{}", self.clock.unix_millis()))
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let card =
            Card::new(card_id, query.title).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut board = self.boards.load(&id).await?;
        board.add_card(card.clone()).map_err(|e| PortError::Validation(e.to_string()))?;
        self.boards.save(&board).await?;
        Ok(CreateCardOutput { card })
    }
}
