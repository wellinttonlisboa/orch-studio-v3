//! Get session health from watchdog policy.

use orch_domain::{AgentSessionId, compute_session_health};

use super::output::GetSessionHealthOutput;
use super::query::GetSessionHealthQuery;
use crate::agent_session::ports::{AgentSessionRepository, SessionBehaviorRepository};
use crate::shared::ports::{Clock, PortError};

/// Handler.
pub struct GetSessionHealthHandler<'a> {
    sessions: &'a dyn AgentSessionRepository,
    behavior: &'a dyn SessionBehaviorRepository,
    clock: &'a dyn Clock,
}

impl<'a> GetSessionHealthHandler<'a> {
    /// Constructs dependencies.
    #[must_use]
    pub const fn new(
        sessions: &'a dyn AgentSessionRepository,
        behavior: &'a dyn SessionBehaviorRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { sessions, behavior, clock }
    }

    /// Computes health.
    pub async fn handle(
        &self,
        query: GetSessionHealthQuery,
    ) -> Result<GetSessionHealthOutput, PortError> {
        let session_id = AgentSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let session = self
            .sessions
            .find_by_id(&session_id)
            .await?
            .ok_or_else(|| PortError::Validation("session not found".into()))?;
        let policy = self.behavior.get(&session_id).await?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Repository("clock millis out of range".into()))?;
        let last = session.updated_at_unix_ms();
        let health = compute_session_health(last, now, policy, query.stopping);
        Ok(GetSessionHealthOutput { health })
    }
}
