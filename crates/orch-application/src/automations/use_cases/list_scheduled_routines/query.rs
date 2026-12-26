//! [`ListScheduledRoutinesQuery`].

/// Filters for listing scheduled routines.
#[derive(Debug, Clone, Default)]
pub struct ListScheduledRoutinesQuery {
    /// When set, include global + project routines for this id.
    pub project_id: Option<String>,
}
