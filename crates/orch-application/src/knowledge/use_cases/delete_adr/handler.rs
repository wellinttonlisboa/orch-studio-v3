use super::query::DeleteAdrQuery;
use crate::knowledge::ports::AdrRepository;
use crate::shared::ports::PortError;
use orch_domain::{AdrId, ProjectId};

pub struct DeleteAdrHandler<'a> {
    repo: &'a dyn AdrRepository,
}
impl<'a> DeleteAdrHandler<'a> {
    pub const fn new(repo: &'a dyn AdrRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, query: DeleteAdrQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let id = AdrId::new(query.adr_id).map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.delete(&project_id, &id).await
    }
}
