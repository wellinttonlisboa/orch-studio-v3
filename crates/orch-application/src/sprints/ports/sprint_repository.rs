//! [`SprintRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{Sprint, SprintId, SprintScope};

use crate::shared::ports::PortError;

#[async_trait]
pub trait SprintRepository: Send + Sync {
    async fn list_by_scope(&self, scope: &SprintScope) -> Result<Vec<Sprint>, PortError>;
    async fn find_by_id(
        &self,
        scope: &SprintScope,
        id: &SprintId,
    ) -> Result<Option<Sprint>, PortError>;
    async fn save(&self, sprint: &Sprint) -> Result<(), PortError>;
    async fn delete(&self, scope: &SprintScope, id: &SprintId) -> Result<(), PortError>;
}
