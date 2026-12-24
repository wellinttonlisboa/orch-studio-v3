//! [`SetActiveProjectQuery`] input.

/// Command to mark a project as recently opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetActiveProjectQuery {
    /// Registry project id.
    pub project_id: String,
}
