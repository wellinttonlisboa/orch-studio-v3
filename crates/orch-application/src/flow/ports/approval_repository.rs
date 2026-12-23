//! [`ApprovalRepository`] outbound port.

use orch_domain::{ApprovalId, ApprovalRequest, ProjectId};

use crate::shared::ports::PortError;

/// Persists approval requests under a project.
#[async_trait::async_trait]
pub trait ApprovalRepository: Send + Sync {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<ApprovalRequest>, PortError>;
    async fn find_by_id(
        &self,
        project_id: &ProjectId,
        id: &ApprovalId,
    ) -> Result<Option<ApprovalRequest>, PortError>;
    async fn save(&self, project_id: &ProjectId, item: &ApprovalRequest) -> Result<(), PortError>;
}
