//! SQLite-backed interactive approval persistence port.

use orch_domain::{
    InteractiveApprovalId, InteractiveApprovalRequest, InteractiveApprovalStatus, ProjectId,
};

use crate::shared::ports::PortError;

/// Lists and stores interactive permission approvals (PR-02).
#[async_trait::async_trait]
pub trait InteractiveApprovalRepository: Send + Sync {
    /// Lists approvals with optional filters.
    async fn list(
        &self,
        project_id: Option<&ProjectId>,
        status: Option<InteractiveApprovalStatus>,
    ) -> Result<Vec<InteractiveApprovalRequest>, PortError>;

    /// Finds one approval by id.
    async fn find_by_id(
        &self,
        id: &InteractiveApprovalId,
    ) -> Result<Option<InteractiveApprovalRequest>, PortError>;

    /// Inserts or replaces an approval row.
    async fn save(&self, item: &InteractiveApprovalRequest) -> Result<(), PortError>;

    /// Counts pending approvals (optionally scoped to a project).
    async fn count_pending(&self, project_id: Option<&ProjectId>) -> Result<u32, PortError>;
}
