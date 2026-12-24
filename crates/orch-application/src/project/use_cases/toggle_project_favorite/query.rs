//! [`ToggleProjectFavoriteQuery`] input.

/// Command to flip the favorite flag for a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToggleProjectFavoriteQuery {
    /// Registry project id.
    pub project_id: String,
    /// When set, assigns the favorite flag instead of toggling.
    pub favorite: Option<bool>,
}
