//! Update RAG config use case.

use crate::project::ports::ProjectRepository;
use crate::rag::ports::RagRepository;
use crate::shared::ports::PortError;
use orch_domain::{ProjectId, RagConfig};

/// Replaces RAG configuration for a project.
pub struct UpdateRagConfigQuery {
    /// Registered project id.
    pub project_id: String,
    /// Whether RAG is enabled.
    pub enabled: bool,
    /// Chunk size in characters.
    pub chunk_size: u32,
    /// Chunk overlap in characters.
    pub chunk_overlap: u32,
    /// Include globs.
    pub include_globs: Vec<String>,
    /// Exclude globs.
    pub exclude_globs: Vec<String>,
}

/// Saved configuration.
/// Result payload.
pub struct UpdateRagConfigOutput {
    /// Persisted config.
    pub config: RagConfig,
}

/// Persists updated RAG settings.
pub struct UpdateRagConfigHandler<'a> {
    projects: &'a dyn ProjectRepository,
    rag: &'a dyn RagRepository,
}

impl<'a> UpdateRagConfigHandler<'a> {
    /// Creates the handler.
    pub const fn new(projects: &'a dyn ProjectRepository, rag: &'a dyn RagRepository) -> Self {
        Self { projects, rag }
    }

    /// Validates and saves configuration.
    pub async fn handle(
        &self,
        query: UpdateRagConfigQuery,
    ) -> Result<UpdateRagConfigOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let config = RagConfig::new(
            query.enabled,
            query.chunk_size,
            query.chunk_overlap,
            query.include_globs,
            query.exclude_globs,
        )
        .map_err(|e| PortError::Validation(e.to_string()))?;
        self.rag.save_config(&project_id, &config).await?;
        Ok(UpdateRagConfigOutput { config })
    }
}
