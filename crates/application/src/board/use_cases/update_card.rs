//! [`UpdateCardHandler`].

use super::create_card::parse_card_size;
use crate::board::ports::BoardRepository;
use crate::shared::ports::PortError;
use domain::{CardId, ProjectId};

/// Changes what a person says about a card.
pub struct UpdateCardQuery {
    pub project_id: String,
    pub card_id: String,
    pub title: String,
    pub description: Option<String>,
    /// Kept when missing.
    pub card_size: Option<String>,
    /// Kept when missing.
    pub label_ids: Option<Vec<String>>,
}

/// Changes an existing card.
pub struct UpdateCardHandler<'a> {
    boards: &'a dyn BoardRepository,
}

impl<'a> UpdateCardHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository) -> Self {
        Self { boards }
    }

    pub async fn handle(&self, query: UpdateCardQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::missing("card.not_found", ""))?;
        card.rename(query.title).map_err(PortError::rejected)?;
        if let Some(description) = query.description {
            card.set_description(description);
        }
        if query.card_size.is_some() {
            let size = parse_card_size(query.card_size.as_deref())?;
            card.resize(size).map_err(PortError::rejected)?;
        }
        if let Some(label_ids) = query.label_ids {
            card.set_label_ids(label_ids);
        }
        edit.save().await
    }
}
