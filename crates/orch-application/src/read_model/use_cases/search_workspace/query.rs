//! [`SearchWorkspaceQuery`].

/// Workspace index search request.
#[derive(Debug, Clone)]
pub struct SearchWorkspaceQuery {
    /// User query string (non-empty).
    pub query: String,
    /// Optional project scope.
    pub project_id: Option<String>,
    /// Maximum hits (default applied in handler when zero).
    pub limit: u32,
}
