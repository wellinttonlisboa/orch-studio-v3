//! Inbound query for sprint report computation.

/// Locates a sprint and scopes board lookups for linked cards.
pub struct ComputeSprintReportQuery {
    /// `"global"` or `"project"`.
    pub scope_kind: String,
    /// Required when `scope_kind` is `"project"`.
    pub project_id: Option<String>,
    /// Sprint id slug.
    pub sprint_id: String,
}
