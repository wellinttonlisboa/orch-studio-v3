//! [`GetMcpRagExposureHandler`].

use super::output::GetMcpRagExposureOutput;
use super::query::GetMcpRagExposureQuery;
use crate::mcp::ports::McpRagExposureRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::ProjectId;

/// Returns MCP RAG exposure for a project.
pub struct GetMcpRagExposureHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn McpRagExposureRepository,
}

impl<'a> GetMcpRagExposureHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn McpRagExposureRepository,
    ) -> Self {
        Self { projects, repo }
    }

    /// Loads policy after validating the project.
    pub async fn handle(
        &self,
        query: GetMcpRagExposureQuery,
    ) -> Result<GetMcpRagExposureOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let exposure = self.repo.get(&project_id).await?;
        Ok(GetMcpRagExposureOutput { exposure })
    }
}
