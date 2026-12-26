//! Query input.

/// Creates a backlog card.
pub struct CreateCardQuery {
    pub project_id: String,
    pub title: String,
    pub card_type: Option<String>,
    pub card_size: Option<String>,
    pub sprint_id: Option<String>,
    pub owner_handle: Option<String>,
}
