//! [`AdrRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{Adr, AdrId, ProjectId};

use crate::shared::ports::PortError;

/// Persists architecture decision records per project.
#[async_trait]
pub trait AdrRepository: Send + Sync {
    /// Lists ADRs for a project.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<Adr>, PortError>;

    /// Finds one ADR by id.
    async fn find_by_id(
        &self,
        project_id: &ProjectId,
        id: &AdrId,
    ) -> Result<Option<Adr>, PortError>;

    /// Inserts or updates an ADR.
    async fn save(&self, project_id: &ProjectId, item: &Adr) -> Result<(), PortError>;

    /// Deletes an ADR when present.
    async fn delete(&self, project_id: &ProjectId, id: &AdrId) -> Result<(), PortError>;
}
