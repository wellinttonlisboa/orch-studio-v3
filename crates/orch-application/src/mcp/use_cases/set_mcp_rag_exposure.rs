//! Set MCP RAG exposure use case.

use crate::mcp::ports::McpRagExposureRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{McpRagExposure, ProjectId};

/// Updates MCP RAG exposure policy for a project.
pub struct SetMcpRagExposureQuery {
    /// Registered project id.
    pub project_id: String,
    /// Expose `rag_search`.
    pub expose_rag_search: bool,
    /// Expose `rag_status`.
    pub expose_rag_status: bool,
    /// Expose `knowledge_list`.
    pub expose_knowledge_list: bool,
}

/// Saved exposure policy.
/// Result payload.
pub struct SetMcpRagExposureOutput {
    /// Persisted flags.
    pub exposure: McpRagExposure,
}

/// Persists MCP RAG exposure flags.
pub struct SetMcpRagExposureHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn McpRagExposureRepository,
}

impl<'a> SetMcpRagExposureHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn McpRagExposureRepository,
    ) -> Self {
        Self { projects, repo }
    }

    /// Saves policy after validating the project.
    pub async fn handle(
        &self,
        query: SetMcpRagExposureQuery,
    ) -> Result<SetMcpRagExposureOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let exposure = McpRagExposure::new(
            query.expose_rag_search,
            query.expose_rag_status,
            query.expose_knowledge_list,
        );
        self.repo.set(&project_id, &exposure).await?;
        Ok(SetMcpRagExposureOutput { exposure })
    }
}
