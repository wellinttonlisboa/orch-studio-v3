use super::output::GetAdrOutput;
use super::query::GetAdrQuery;
use crate::knowledge::ports::AdrRepository;
use crate::shared::ports::PortError;
use orch_domain::{AdrId, ProjectId};

pub struct GetAdrHandler<'a> {
    repo: &'a dyn AdrRepository,
}
impl<'a> GetAdrHandler<'a> {
    pub const fn new(repo: &'a dyn AdrRepository) -> Self {
        Self { repo }
    }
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
