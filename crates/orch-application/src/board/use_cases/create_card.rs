//! [`CreateCardHandler`].

use crate::board::ports::{BoardRepository, CardSpecScaffolder};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use orch_domain::{Board, Card, CardId, CardSize, CardType, CreateCardParams, ProjectId};

/// Creates a backlog card.
pub struct CreateCardQuery {
    pub project_id: String,
    pub title: String,
    pub card_type: Option<String>,
    pub card_size: Option<String>,
    pub sprint_id: Option<String>,
    pub owner_handle: Option<String>,
}

/// Newly created card.
/// Result payload.
pub struct CreateCardOutput {
    pub card: Card,
}

/// Adds a card to the project board.
pub struct CreateCardHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    spec_scaffolder: &'a dyn CardSpecScaffolder,
    clock: &'a dyn Clock,
}

impl<'a> CreateCardHandler<'a> {
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        spec_scaffolder: &'a dyn CardSpecScaffolder,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, boards, spec_scaffolder, clock }
    }

    pub async fn handle(&self, query: CreateCardQuery) -> Result<CreateCardOutput, PortError> {
        let id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&id).await?.is_none() {
            return Err(PortError::Validation("project not found".to_owned()));
        }
        let card_type = parse_card_type(query.card_type.as_deref())?;
        let card_size = parse_card_size(query.card_size.as_deref())?;
        let mut edit = self.boards.edit(&id).await?;
        let card_id = free_card_id(edit.board_mut(), self.clock.unix_millis())?;
        let card = Card::create(CreateCardParams {
            id: card_id,
            title: query.title,
            description: None,
            card_type,
            card_size,
            sprint_id: query.sprint_id,
            owner_handle: query.owner_handle,
        })
        .map_err(|e| PortError::Validation(e.to_string()))?;
        self.spec_scaffolder.scaffold_new_card(&id, &card).await?;
        edit.board_mut()
            .add_card(card.clone())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        edit.save().await?;
        Ok(CreateCardOutput { card })
    }
}

/// Ids carry the creation time; cards created in the same millisecond take the next free one.
fn free_card_id(board: &Board, unix_millis: u64) -> Result<CardId, PortError> {
    for stamp in unix_millis.. {
        let id = CardId::new(format!("card-{stamp}"))
            .map_err(|e| PortError::Validation(e.to_string()))?;
        if board.card(&id).is_none() {
            return Ok(id);
        }
    }
    Err(PortError::Repository("card ids exhausted".to_owned()))
}

fn parse_card_type(raw: Option<&str>) -> Result<CardType, PortError> {
    let Some(token) = raw else {
        return Ok(CardType::default());
    };
    CardType::from_str_token(token)
        .ok_or_else(|| PortError::Validation(format!("invalid card_type: {token}")))
}

fn parse_card_size(raw: Option<&str>) -> Result<CardSize, PortError> {
    let Some(token) = raw else {
        return Ok(CardSize::default());
    };
    CardSize::from_str_token(token)
        .ok_or_else(|| PortError::Validation(format!("invalid card_size: {token}")))
}
