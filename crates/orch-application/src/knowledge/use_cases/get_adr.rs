//! Get ADR use case.

use crate::knowledge::ports::AdrRepository;
use crate::shared::ports::PortError;
use orch_domain::{Adr, AdrId, ProjectId};

/// Loads an ADR by id.
pub struct GetAdrQuery {
    /// Registered project id.
    pub project_id: String,
    /// ADR id slug.
    pub adr_id: String,
}

/// Loaded ADR.
/// Result payload.
pub struct GetAdrOutput {
    /// Requested ADR.
    pub item: Adr,
}

/// Loads one ADR.
pub struct GetAdrHandler<'a> {
    repo: &'a dyn AdrRepository,
}
impl<'a> GetAdrHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn AdrRepository) -> Self {
        Self { repo }
    }
    /// Returns the ADR aggregate by id.
    pub async fn handle(&self, query: GetAdrQuery) -> Result<GetAdrOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let id = AdrId::new(query.adr_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let item = self
            .repo
            .find_by_id(&project_id, &id)
            .await?
            .ok_or_else(|| PortError::Validation("adr not found".into()))?;
        Ok(GetAdrOutput { item })
    }
}
