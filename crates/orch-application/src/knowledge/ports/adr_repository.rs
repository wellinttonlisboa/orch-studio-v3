//! [`AdrRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{Adr, AdrId, ProjectId};

use crate::shared::ports::PortError;

#[async_trait]
pub trait AdrRepository: Send + Sync {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<Adr>, PortError>;
    async fn find_by_id(
        &self,
        project_id: &ProjectId,
        id: &AdrId,
    ) -> Result<Option<Adr>, PortError>;
    async fn save(&self, project_id: &ProjectId, item: &Adr) -> Result<(), PortError>;
    async fn delete(&self, project_id: &ProjectId, id: &AdrId) -> Result<(), PortError>;
}
