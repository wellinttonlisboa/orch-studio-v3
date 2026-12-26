//! [`LabelGroupRepository`] — delivery taxonomy persistence.

use orch_domain::{LabelGroup, LabelGroupId, ProjectId};

use crate::shared::ports::PortError;

/// Outbound port for label groups (global + per-project).
#[async_trait::async_trait]
pub trait LabelGroupRepository: Send + Sync {
    /// Lists groups for `project_id` plus global groups when `project_id` is set.
    async fn list_for_scope(
        &self,
        project_id: Option<&ProjectId>,
    ) -> Result<Vec<LabelGroup>, PortError>;

    /// Persists one group (insert or update).
    async fn upsert(&self, group: &LabelGroup) -> Result<(), PortError>;

    /// Deletes a group by id within optional project scope.
    async fn delete(
        &self,
        id: &LabelGroupId,
        project_id: Option<&ProjectId>,
    ) -> Result<(), PortError>;
}
