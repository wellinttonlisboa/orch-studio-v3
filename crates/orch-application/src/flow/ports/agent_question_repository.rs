//! [`AgentQuestionRepository`] outbound port.

use orch_domain::{AgentQuestion, AgentQuestionId, ProjectId};

use crate::shared::ports::PortError;

/// Persists agent questions under a project.
#[async_trait::async_trait]
pub trait AgentQuestionRepository: Send + Sync {
    /// Lists agent questions for the project.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<AgentQuestion>, PortError>;
    /// Finds one question by id.
    async fn find_by_id(
        &self,
        project_id: &ProjectId,
        id: &AgentQuestionId,
    ) -> Result<Option<AgentQuestion>, PortError>;
    /// Inserts or replaces a question row.
    async fn save(&self, project_id: &ProjectId, item: &AgentQuestion) -> Result<(), PortError>;
}
