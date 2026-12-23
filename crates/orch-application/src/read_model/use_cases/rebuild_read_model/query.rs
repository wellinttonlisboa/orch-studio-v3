//! [`RebuildReadModelQuery`].

/// Rebuild scope for the workspace index.
#[derive(Debug, Clone, Default)]
pub struct RebuildReadModelQuery {
    /// When set, rebuild only this project's rows.
    pub project_id: Option<String>,
}
