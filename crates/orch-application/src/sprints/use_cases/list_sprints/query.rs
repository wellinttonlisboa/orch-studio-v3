//! Query input.

/// Lists sprints in a scope.
pub struct ListSprintsQuery {
    /// `"global"` or `"project"`.
    pub scope_kind: String,
    /// Required when `scope_kind` is `"project"`.
    pub project_id: Option<String>,
}
