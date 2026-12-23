use super::query::DeleteMemoryQuery;
use crate::knowledge::ports::MemoryRepository;
use crate::shared::ports::PortError;
use orch_domain::{MemoryId, ProjectId};

pub struct DeleteMemoryHandler<'a> {
    repo: &'a dyn MemoryRepository,
}
impl<'a> DeleteMemoryHandler<'a> {
    pub const fn new(repo: &'a dyn MemoryRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, query: DeleteMemoryQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let id =
            MemoryId::new(query.memory_id).map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.delete(&project_id, &id).await
    }
}
