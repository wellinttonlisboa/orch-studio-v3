//! [`SprintRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{Sprint, SprintId, SprintScope};

use crate::shared::ports::PortError;

/// Persists sprints in global or per-project storage.
#[async_trait]
pub trait SprintRepository: Send + Sync {
    /// Lists sprints for the given scope.
    async fn list_by_scope(&self, scope: &SprintScope) -> Result<Vec<Sprint>, PortError>;

    /// Finds one sprint by id within a scope.
    async fn find_by_id(
        &self,
        scope: &SprintScope,
        id: &SprintId,
    ) -> Result<Option<Sprint>, PortError>;

    /// Inserts or updates a sprint.
    async fn save(&self, sprint: &Sprint) -> Result<(), PortError>;

    /// Removes a sprint when present.
    async fn delete(&self, scope: &SprintScope, id: &SprintId) -> Result<(), PortError>;
}
