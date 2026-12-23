//! Query input.

/// Creates a sprint in a global or project scope.
pub struct CreateSprintQuery {
    /// `"global"` or `"project"`.
    pub scope_kind: String,
    /// Required when `scope_kind` is `"project"`.
    pub project_id: Option<String>,
    /// Sprint name.
    pub name: String,
    /// Sprint goal text.
    pub goal: String,
    /// Sprint start instant (Unix ms).
    pub start_date_unix_ms: i64,
    /// Optional sprint end instant (Unix ms).
    pub end_date_unix_ms: Option<i64>,
}
