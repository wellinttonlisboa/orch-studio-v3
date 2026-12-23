//! Query input.

/// Updates sprint metadata and optional status.
pub struct UpdateSprintQuery {
    /// `"global"` or `"project"`.
    pub scope_kind: String,
    /// Required when `scope_kind` is `"project"`.
    pub project_id: Option<String>,
    /// Sprint id slug.
    pub sprint_id: String,
    /// Sprint name.
    pub name: String,
    /// Sprint goal text.
    pub goal: String,
    /// Sprint start instant (Unix ms).
    pub start_date_unix_ms: i64,
    /// Optional sprint end instant (Unix ms).
    pub end_date_unix_ms: Option<i64>,
    /// Optional status token.
    pub status: Option<String>,
}
