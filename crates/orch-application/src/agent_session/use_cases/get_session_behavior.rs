//! Load session watchdog behavior.

use crate::agent_session::ports::{AgentSessionRepository, SessionBehaviorRepository};
use crate::shared::ports::PortError;
use orch_domain::{AgentSessionId, SessionWatchdogPolicy};

/// Load watchdog policy for a session.
pub struct GetSessionBehaviorQuery {
    /// Agent session id.
    pub session_id: String,
}

/// Effective policy.
pub struct GetSessionBehaviorOutput {
    /// Watchdog policy.
    pub policy: SessionWatchdogPolicy,
}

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
