//! Reindex project RAG use case.

use crate::project::ports::ProjectRepository;
use crate::rag::ports::{RagIndexPort, RagRepository};
use crate::shared::ports::PortError;
use orch_domain::{ProjectId, RagIndexStatus};

/// Triggers a full RAG reindex for a project.
pub struct ReindexProjectRagQuery {
    /// Registered project id.
    pub project_id: String,
}

/// Post-reindex status snapshot.
/// Result payload.
pub struct ReindexProjectRagOutput {
    /// Observed index status.
    pub status: RagIndexStatus,
}

/// Rebuilds the FTS index for a project.
pub struct ReindexProjectRagHandler<'a> {
    projects: &'a dyn ProjectRepository,
    rag: &'a dyn RagRepository,
    index: &'a dyn RagIndexPort,
}

impl<'a> ReindexProjectRagHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        rag: &'a dyn RagRepository,
        index: &'a dyn RagIndexPort,
    ) -> Self {
        Self { projects, rag, index }
    }

    /// Reindexes when RAG is enabled.
    pub async fn handle(
        &self,
        query: ReindexProjectRagQuery,
    ) -> Result<ReindexProjectRagOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let config = self.rag.get_config(&project_id).await?;
        if !config.enabled() {
            return Err(PortError::Validation("rag is disabled for this project".into()));
        }
        self.index.reindex_project(&project_id).await?;
        let status = self.rag.get_status(&project_id).await?;
        Ok(ReindexProjectRagOutput { status })
    }
}
