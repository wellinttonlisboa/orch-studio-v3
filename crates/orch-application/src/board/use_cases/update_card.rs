//! [`UpdateCardHandler`].

use crate::board::ports::BoardRepository;
use crate::shared::ports::PortError;
use orch_domain::{CardId, ProjectId};

/// Renames a card.
pub struct UpdateCardQuery {
    pub project_id: String,
    pub card_id: String,
    pub title: String,
    pub description: Option<String>,
}

/// Renames an existing card.
pub struct UpdateCardHandler<'a> {
    boards: &'a dyn BoardRepository,
}

impl<'a> UpdateCardHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository) -> Self {
        Self { boards }
    }

    pub async fn handle(&self, query: UpdateCardQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        card.rename(query.title).map_err(|e| PortError::Validation(e.to_string()))?;
        if let Some(description) = query.description {
            card.set_description(description);
        }
        edit.save().await
    }
}
