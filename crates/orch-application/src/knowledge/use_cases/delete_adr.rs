//! Delete ADR use case.

use crate::knowledge::ports::AdrRepository;
use crate::shared::ports::PortError;
use orch_domain::{AdrId, ProjectId};

/// Deletes an ADR by id.
pub struct DeleteAdrQuery {
    /// Registered project id.
    pub project_id: String,
    /// ADR id slug.
    pub adr_id: String,
}

/// Deletes an ADR.
pub struct DeleteAdrHandler<'a> {
    repo: &'a dyn AdrRepository,
}
impl<'a> DeleteAdrHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn AdrRepository) -> Self {
        Self { repo }
    }
    /// Removes the ADR from the repository.
    pub async fn handle(&self, query: DeleteAdrQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let id = AdrId::new(query.adr_id).map_err(PortError::rejected)?;
        self.repo.delete(&project_id, &id).await
    }
}
