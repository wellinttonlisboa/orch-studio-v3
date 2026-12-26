//! Outbound port for session economics metrics.

use async_trait::async_trait;
use orch_domain::{ProjectId, SessionMetricRecord};

use crate::shared::ports::PortError;

/// Append-only session metrics of a project, on this machine.
#[async_trait]
pub trait SessionMetricRepository: Send + Sync {
    /// Appends a metric row.
    async fn append(
        &self,
        project_id: &ProjectId,
        record: &SessionMetricRecord,
    ) -> Result<(), PortError>;

    /// Lists metrics for a project (newest last).
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<SessionMetricRecord>, PortError>;
}
