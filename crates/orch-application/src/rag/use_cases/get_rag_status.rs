//! Get RAG status use case.

use crate::project::ports::ProjectRepository;
use crate::rag::ports::RagRepository;
use crate::shared::ports::PortError;
use orch_domain::{ProjectId, RagConfig, RagIndexStatus};

/// Loads RAG configuration and index status for a project.
pub struct GetRagStatusQuery {
    /// Registered project id.
    pub project_id: String,
}

/// RAG config plus observed index status.
/// Result payload.
pub struct GetRagStatusOutput {
    /// Persisted configuration.
    pub config: RagConfig,
    /// On-disk index snapshot.
    pub status: RagIndexStatus,
}

/// Returns RAG config and index status.
pub struct GetRagStatusHandler<'a> {
    projects: &'a dyn ProjectRepository,
    rag: &'a dyn RagRepository,
}

impl<'a> GetRagStatusHandler<'a> {
    /// Creates the handler.
    pub const fn new(projects: &'a dyn ProjectRepository, rag: &'a dyn RagRepository) -> Self {
        Self { projects, rag }
    }

    /// Executes the query.
    pub async fn handle(&self, query: GetRagStatusQuery) -> Result<GetRagStatusOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let config = self.rag.get_config(&project_id).await?;
        let status = self.rag.get_status(&project_id).await?;
        Ok(GetRagStatusOutput { config, status })
    }
}
