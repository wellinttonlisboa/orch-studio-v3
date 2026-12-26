//! [`AgentSessionRepository`] persistence port.

use async_trait::async_trait;
use orch_domain::{AgentSession, AgentSessionId, ProjectId};

use crate::shared::ports::PortError;

/// Persists free-form agent sessions under `.orch-v3/sessions/`.
#[async_trait]
pub trait AgentSessionRepository: Send + Sync {
    /// Lists sessions for a project (newest first).
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<AgentSession>, PortError>;

    /// Loads one session scoped to a project.
    async fn get(
        &self,
        project_id: &ProjectId,
        session_id: &AgentSessionId,
    ) -> Result<Option<AgentSession>, PortError>;

    /// Creates or replaces a session document.
    async fn save(&self, session: &AgentSession) -> Result<(), PortError>;

    /// Deletes a session when owned by the project.
    async fn delete(
        &self,
        project_id: &ProjectId,
        session_id: &AgentSessionId,
    ) -> Result<(), PortError>;

    /// Locates a session across registered projects.
    async fn find_by_id(
        &self,
        session_id: &AgentSessionId,
    ) -> Result<Option<AgentSession>, PortError>;
}
