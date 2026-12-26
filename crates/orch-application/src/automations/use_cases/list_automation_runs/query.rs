//! [`ListAutomationRunsQuery`].

#[derive(Debug, Clone, Default)]
pub struct ListAutomationRunsQuery {
    pub project_id: Option<String>,
    pub source_kind: Option<String>,
    pub limit: u32,
}
