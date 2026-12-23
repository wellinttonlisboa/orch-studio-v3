//! [`ApprovalRepository`] outbound port.

use orch_domain::{ApprovalId, ApprovalRequest, ProjectId};

use crate::shared::ports::PortError;

/// Persists approval requests under a project.
#[async_trait::async_trait]
pub trait ApprovalRepository: Send + Sync {
    /// Lists every approval row stored for the project.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<ApprovalRequest>, PortError>;
    /// Finds one approval by id.
    async fn find_by_id(
        &self,
        project_id: &ProjectId,
        id: &ApprovalId,
    ) -> Result<Option<ApprovalRequest>, PortError>;
    /// Inserts or replaces an approval row.
    async fn save(&self, project_id: &ProjectId, item: &ApprovalRequest) -> Result<(), PortError>;
}
