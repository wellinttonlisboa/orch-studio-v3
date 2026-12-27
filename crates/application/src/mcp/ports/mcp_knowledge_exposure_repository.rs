//! [`McpKnowledgeExposureRepository`] outbound port.

use async_trait::async_trait;
use domain::{McpKnowledgeExposure, ProjectId};

use crate::shared::ports::PortError;

/// Persists which of the tools about its knowledge a project exposes via MCP.
#[async_trait]
pub trait McpKnowledgeExposureRepository: Send + Sync {
    /// Reads policy or defaults.
    async fn get(&self, project_id: &ProjectId) -> Result<McpKnowledgeExposure, PortError>;

    /// Writes policy for a project.
    async fn set(
        &self,
        project_id: &ProjectId,
        exposure: &McpKnowledgeExposure,
    ) -> Result<(), PortError>;
}
