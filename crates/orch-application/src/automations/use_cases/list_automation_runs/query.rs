//! [`ListAutomationRunsQuery`].

/// Filters for listing automation run history.
#[derive(Debug, Clone, Default)]
pub struct ListAutomationRunsQuery {
    /// Optional project id filter.
    pub project_id: Option<String>,
    /// Optional source kind token (`event` or `routine`).
    pub source_kind: Option<String>,
    /// Maximum rows to return (clamped server-side).
    pub limit: u32,
}
