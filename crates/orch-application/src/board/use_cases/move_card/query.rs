//! Query input.

/// Changes card column.
pub struct MoveCardQuery {
    pub project_id: String,
    pub card_id: String,
    /// Stable status token (`backlog`, `in_progress`, …).
    pub status: String,
}
