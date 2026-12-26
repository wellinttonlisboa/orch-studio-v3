//! [`ListEventTriggersQuery`].

/// Filters for listing event triggers.
#[derive(Debug, Clone, Default)]
pub struct ListEventTriggersQuery {
    /// When set, include global + project triggers for this id.
    pub project_id: Option<String>,
    /// Optional event kind token filter.
    pub event_kind: Option<String>,
}
