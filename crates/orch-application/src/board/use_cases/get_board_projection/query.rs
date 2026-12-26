//! [`GetBoardProjectionQuery`].

/// Board projection filters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetBoardProjectionQuery {
    /// Project id.
    pub project_id: String,
    /// `status` or `type`.
    pub group_by: Option<String>,
    /// `mine` or `all`.
    pub ownership: Option<String>,
    /// Case-insensitive title search.
    pub search: Option<String>,
    /// When set, card must include this label id.
    pub label_id: Option<String>,
    /// Developer handle for **mine** filter.
    pub viewer_handle: Option<String>,
}
