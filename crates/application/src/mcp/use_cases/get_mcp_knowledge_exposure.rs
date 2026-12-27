//! Get MCP knowledge exposure use case.

use crate::mcp::ports::McpKnowledgeExposureRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use domain::{McpKnowledgeExposure, ProjectId};

/// Reads MCP knowledge exposure policy for a project.
pub struct GetMcpKnowledgeExposureQuery {
    /// Registered project id.
    pub project_id: String,
}

/// Exposure policy.
/// Result payload.
pub struct GetMcpKnowledgeExposureOutput {
    /// Tool exposure flags.
    pub exposure: McpKnowledgeExposure,
}

/// Returns MCP knowledge exposure for a project.
pub struct GetMcpKnowledgeExposureHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn McpKnowledgeExposureRepository,
}

impl<'a> GetMcpKnowledgeExposureHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn McpKnowledgeExposureRepository,
    ) -> Self {
        Self { projects, repo }
    }

    /// Loads policy after validating the project.
    pub async fn handle(
        &self,
        query: GetMcpKnowledgeExposureQuery,
    ) -> Result<GetMcpKnowledgeExposureOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::missing("project.not_found", ""));
        }
        let exposure = self.repo.get(&project_id).await?;
        Ok(GetMcpKnowledgeExposureOutput { exposure })
    }
}
