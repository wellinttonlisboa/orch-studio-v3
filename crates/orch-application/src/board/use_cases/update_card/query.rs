//! Query input.

/// Renames a card.
pub struct UpdateCardQuery {
    pub project_id: String,
    pub card_id: String,
    pub title: String,
    pub description: Option<String>,
}
