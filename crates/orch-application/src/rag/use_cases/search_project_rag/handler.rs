//! [`SearchProjectRagHandler`].

use super::output::SearchProjectRagOutput;
use super::query::SearchProjectRagQuery;
use crate::project::ports::ProjectRepository;
use crate::rag::ports::{RagIndexPort, RagRepository};
use crate::shared::ports::PortError;
use orch_domain::{ProjectId, RagError};

/// Queries the project RAG index.
pub struct SearchProjectRagHandler<'a> {
    projects: &'a dyn ProjectRepository,
    rag: &'a dyn RagRepository,
    index: &'a dyn RagIndexPort,
}

impl<'a> SearchProjectRagHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        rag: &'a dyn RagRepository,
        index: &'a dyn RagIndexPort,
    ) -> Self {
        Self { projects, rag, index }
    }

    /// Runs search when RAG is enabled.
    pub async fn handle(
        &self,
        query: SearchProjectRagQuery,
    ) -> Result<SearchProjectRagOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let trimmed = query.query.trim();
        if trimmed.is_empty() {
            return Err(PortError::Validation(
                RagError::InvalidQuery("query is empty".into()).to_string(),
            ));
        }
        let config = self.rag.get_config(&project_id).await?;
        if !config.enabled() {
            return Err(PortError::Validation("rag is disabled for this project".into()));
        }
        let limit = query.limit.clamp(1, 50);
        let hits = self.index.search_project(&project_id, trimmed, limit).await?;
        Ok(SearchProjectRagOutput { hits })
    }
}
