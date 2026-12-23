//! Query input.

/// Deletes a card.
pub struct DeleteCardQuery {
    pub project_id: String,
    pub card_id: String,
}
