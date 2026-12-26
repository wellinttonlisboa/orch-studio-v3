//! List stage hooks query.

/// Filters for listing stage hooks.
pub struct ListStageHooksQuery {
    /// Optional owning project id token.
    pub project_id: Option<String>,
    /// Optional journey stage filter token.
    pub stage: Option<String>,
    /// Optional pre/post timing filter token.
    pub timing: Option<String>,
}
