//! [`AgentQuestionRepository`] outbound port.

use orch_domain::{AgentQuestion, AgentQuestionId, ProjectId};

use crate::shared::ports::PortError;

/// Persists agent questions under a project.
#[async_trait::async_trait]
pub trait AgentQuestionRepository: Send + Sync {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<AgentQuestion>, PortError>;
    async fn find_by_id(
        &self,
        project_id: &ProjectId,
        id: &AgentQuestionId,
    ) -> Result<Option<AgentQuestion>, PortError>;
    async fn save(&self, project_id: &ProjectId, item: &AgentQuestion) -> Result<(), PortError>;
}
