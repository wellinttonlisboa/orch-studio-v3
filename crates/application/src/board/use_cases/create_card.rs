//! [`CreateCardHandler`].

use crate::board::ports::BoardRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use domain::{
    Board, Card, CardId, CardSize, CreateCardParams, ProjectId, card_prefix_of, next_card_human_id,
};

/// Creates a backlog card.
pub struct CreateCardQuery {
    pub project_id: String,
    pub title: String,
    pub description: Option<String>,
    pub card_size: Option<String>,
    pub sprint_id: Option<String>,
    pub owner_handle: Option<String>,
    pub label_ids: Vec<String>,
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
        let id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let Some(project) = self.projects.find_by_id(&id).await? else {
            return Err(PortError::missing("project.not_found", ""));
        };
        let card_size = parse_card_size(query.card_size.as_deref())?;
        let mut edit = self.boards.edit(&id).await?;
        let card_id = free_card_id(edit.board_mut(), self.clock.unix_millis())?;
        let prefix = card_prefix_of(project.display_name().as_str());
        let human_id =
            next_card_human_id(&prefix, edit.board_mut().cards()).map_err(PortError::rejected)?;
        let mut card = Card::create(CreateCardParams {
            id: card_id,
            human_id: Some(human_id),
            title: query.title,
            description: query.description,
            card_size,
            sprint_id: query.sprint_id,
            owner_handle: query.owner_handle,
        })
        .map_err(PortError::rejected)?;
        card.set_label_ids(query.label_ids);
        edit.board_mut().add_card(card.clone()).map_err(PortError::rejected)?;
        edit.save().await?;
        Ok(CreateCardOutput { card })
    }
}

/// Ids carry the creation time; cards created in the same millisecond take the next free one.
fn free_card_id(board: &Board, unix_millis: u64) -> Result<CardId, PortError> {
    for stamp in unix_millis.. {
        let id = CardId::new(format!("card-{stamp}")).map_err(PortError::rejected)?;
        if board.card(&id).is_none() {
            return Ok(id);
        }
    }
    Err(PortError::Repository("card ids exhausted".to_owned()))
}

pub(super) fn parse_card_size(raw: Option<&str>) -> Result<CardSize, PortError> {
    let Some(token) = raw else {
        return Ok(CardSize::default());
    };
    CardSize::from_str_token(token)
        .ok_or_else(|| PortError::invalid("request.invalid_value", token.to_string()))
}
