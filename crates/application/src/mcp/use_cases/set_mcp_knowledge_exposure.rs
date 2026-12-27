//! Set MCP knowledge exposure use case.

use crate::mcp::ports::McpKnowledgeExposureRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use domain::{McpKnowledgeExposure, ProjectId};

/// Updates MCP knowledge exposure policy for a project.
pub struct SetMcpKnowledgeExposureQuery {
    /// Registered project id.
    pub project_id: String,
    /// Expose `knowledge_search`.
    pub search: bool,
    /// Expose `knowledge_list`.
    pub list: bool,
}

/// Saved exposure policy.
/// Result payload.
pub struct SetMcpKnowledgeExposureOutput {
    /// Persisted flags.
    pub exposure: McpKnowledgeExposure,
}

/// Persists MCP knowledge exposure flags.
pub struct SetMcpKnowledgeExposureHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn McpKnowledgeExposureRepository,
}

impl<'a> SetMcpKnowledgeExposureHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn McpKnowledgeExposureRepository,
    ) -> Self {
        Self { projects, repo }
    }

    /// Saves policy after validating the project.
    pub async fn handle(
        &self,
        query: SetMcpKnowledgeExposureQuery,
    ) -> Result<SetMcpKnowledgeExposureOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::missing("project.not_found", ""));
        }
        let exposure = McpKnowledgeExposure { search: query.search, list: query.list };
        self.repo.set(&project_id, &exposure).await?;
        Ok(SetMcpKnowledgeExposureOutput { exposure })
    }
}
