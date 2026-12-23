//! Query input.

/// Creates a backlog card.
pub struct CreateCardQuery {
    pub project_id: String,
    pub title: String,
}
