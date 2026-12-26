//! [`ListAutomationRunsHandler`].

use crate::automations::ports::{AutomationRunListCriteria, AutomationRunRepository};
use crate::shared::ports::PortError;
use orch_domain::{AutomationRun, AutomationSourceKind};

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

/// Listed automation runs.
#[derive(Debug, Clone)]
pub struct ListAutomationRunsOutput {
    /// Matching history rows, newest first.
    pub runs: Vec<AutomationRun>,
}

const MAX_LIMIT: u32 = 200;

/// Lists recent automation run history rows.
pub struct ListAutomationRunsHandler<'a> {
    runs: &'a dyn AutomationRunRepository,
}

impl<'a> ListAutomationRunsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(runs: &'a dyn AutomationRunRepository) -> Self {
        Self { runs }
    }

    /// Returns runs matching optional project and source filters.
    pub async fn handle(
        &self,
        query: ListAutomationRunsQuery,
    ) -> Result<ListAutomationRunsOutput, PortError> {
        let limit = query.limit.clamp(1, MAX_LIMIT);
        let source_kind = match query.source_kind {
            None => None,
            Some(raw) => Some(
                AutomationSourceKind::from_str_token(&raw)
                    .map_err(|e| PortError::Validation(e.to_string()))?,
            ),
        };
        let rows = self
            .runs
            .list(&AutomationRunListCriteria { project_id: query.project_id, source_kind, limit })
            .await?;
        Ok(ListAutomationRunsOutput { runs: rows })
    }
}
