//! [`CreateAdrHandler`].

use super::output::CreateAdrOutput;
use super::query::CreateAdrQuery;
use crate::knowledge::ports::AdrRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use orch_domain::{Adr, AdrId, ProjectId};

/// Creates an ADR.
pub struct CreateAdrHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn AdrRepository,
    clock: &'a dyn Clock,
}
impl<'a> CreateAdrHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn AdrRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, repo, clock }
    }
    /// Persists a new architecture decision record.
    pub async fn handle(&self, query: CreateAdrQuery) -> Result<CreateAdrOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let now = crate::shared::ports::domain_unix_ms(self.clock)?;
        let id =
            AdrId::new(format!("adr-{now}")).map_err(|e| PortError::Validation(e.to_string()))?;
        let item =
            Adr::new(id, query.title, query.context, query.decision, query.consequences, now)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.save(&project_id, &item).await?;
        Ok(CreateAdrOutput { item })
    }
}
