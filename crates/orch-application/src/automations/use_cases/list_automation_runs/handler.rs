//! [`ListAutomationRunsHandler`].

use orch_domain::AutomationSourceKind;

use super::output::ListAutomationRunsOutput;
use super::query::ListAutomationRunsQuery;
use crate::automations::ports::{AutomationRunListCriteria, AutomationRunRepository};
use crate::shared::ports::PortError;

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
