//! [`McpRagExposureRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{McpRagExposure, ProjectId};

use crate::shared::ports::PortError;

/// Persists which built-in RAG/knowledge tools a project exposes via MCP.
#[async_trait]
pub trait McpRagExposureRepository: Send + Sync {
    /// Reads policy or defaults.
    async fn get(&self, project_id: &ProjectId) -> Result<McpRagExposure, PortError>;

    /// Writes policy for a project.
    async fn set(&self, project_id: &ProjectId, exposure: &McpRagExposure)
    -> Result<(), PortError>;
}
