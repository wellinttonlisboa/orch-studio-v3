//! Load session watchdog behavior.

use orch_domain::AgentSessionId;

use super::output::GetSessionBehaviorOutput;
use super::query::GetSessionBehaviorQuery;
use crate::agent_session::ports::{AgentSessionRepository, SessionBehaviorRepository};
use crate::shared::ports::PortError;

/// Handler.
pub struct GetSessionBehaviorHandler<'a> {
    sessions: &'a dyn AgentSessionRepository,
    behavior: &'a dyn SessionBehaviorRepository,
}

impl<'a> GetSessionBehaviorHandler<'a> {
    /// Constructs dependencies.
    #[must_use]
    pub const fn new(
        sessions: &'a dyn AgentSessionRepository,
        behavior: &'a dyn SessionBehaviorRepository,
    ) -> Self {
        Self { sessions, behavior }
    }

    /// Loads policy after verifying the session exists.
    pub async fn handle(
        &self,
        query: GetSessionBehaviorQuery,
    ) -> Result<GetSessionBehaviorOutput, PortError> {
        let session_id = AgentSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let _session = self
            .sessions
            .find_by_id(&session_id)
            .await?
            .ok_or_else(|| PortError::Validation("session not found".into()))?;
        let policy = self.behavior.get(&session_id).await?;
        Ok(GetSessionBehaviorOutput { policy })
    }
}
