//! [`AutomationRunRepository`].

use async_trait::async_trait;
use orch_domain::{AutomationRun, AutomationRunId, AutomationSourceKind};

use crate::shared::ports::PortError;

/// Filters for listing automation run history.
#[derive(Debug, Clone, Default)]
pub struct AutomationRunListCriteria {
    /// Limit to one project when set.
    pub project_id: Option<String>,
    /// Limit to trigger or routine runs.
    pub source_kind: Option<AutomationSourceKind>,
    /// Maximum rows (handler clamps).
    pub limit: u32,
}

/// Persisted automation execution history.
#[async_trait]
pub trait AutomationRunRepository: Send + Sync {
    /// Appends a run row.
    async fn record(&self, run: &AutomationRun) -> Result<(), PortError>;

    /// Lists recent runs matching criteria.
    async fn list(
        &self,
        criteria: &AutomationRunListCriteria,
    ) -> Result<Vec<AutomationRun>, PortError>;

    /// Loads one run when present.
    async fn find_by_id(&self, id: &AutomationRunId) -> Result<Option<AutomationRun>, PortError>;
}
