//! Update ADR use case.

use crate::knowledge::ports::AdrRepository;
use crate::shared::ports::{Clock, PortError};
use orch_domain::{AdrId, ProjectId};

/// Updates ADR content and optional status.
pub struct UpdateAdrQuery {
    /// Registered project id.
    pub project_id: String,
    /// ADR id slug.
    pub adr_id: String,
    /// ADR title.
    pub title: String,
    /// ADR context section.
    pub context: String,
    /// ADR decision section.
    pub decision: String,
    /// ADR consequences section.
    pub consequences: String,
    /// Optional status token.
    pub status: Option<String>,
}

/// Updates an ADR.
pub struct UpdateAdrHandler<'a> {
    repo: &'a dyn AdrRepository,
    clock: &'a dyn Clock,
}
impl<'a> UpdateAdrHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn AdrRepository, clock: &'a dyn Clock) -> Self {
        Self { repo, clock }
    }
    /// Applies content and optional status changes.
    pub async fn handle(&self, query: UpdateAdrQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let id = AdrId::new(query.adr_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut item = self
            .repo
            .find_by_id(&project_id, &id)
            .await?
            .ok_or_else(|| PortError::Validation("adr not found".into()))?;
        let now = crate::shared::ports::domain_unix_ms(self.clock)?;
        item.update_content(query.title, query.context, query.decision, query.consequences, now)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        if let Some(status) = query.status {
            item.set_status_from_token(&status, now)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        }
        self.repo.save(&project_id, &item).await
    }
}
