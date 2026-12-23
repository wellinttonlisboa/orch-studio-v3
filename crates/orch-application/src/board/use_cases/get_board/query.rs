//! Query input.

/// Loads a board by project id.
pub struct GetBoardQuery {
    /// Registered project slug.
    pub project_id: String,
}
