//! Update session watchdog behavior.

use orch_domain::{AgentSessionId, SessionInputMode, SessionWatchdogPolicy};

use super::output::UpdateSessionBehaviorOutput;
use super::query::UpdateSessionBehaviorQuery;
use crate::agent_session::ports::{AgentSessionRepository, SessionBehaviorRepository};
use crate::shared::ports::PortError;

/// Handler.
pub struct UpdateSessionBehaviorHandler<'a> {
    sessions: &'a dyn AgentSessionRepository,
    behavior: &'a dyn SessionBehaviorRepository,
}

impl<'a> UpdateSessionBehaviorHandler<'a> {
    /// Constructs dependencies.
    #[must_use]
    pub const fn new(
        sessions: &'a dyn AgentSessionRepository,
        behavior: &'a dyn SessionBehaviorRepository,
    ) -> Self {
        Self { sessions, behavior }
    }

    /// Persists policy.
    pub async fn handle(
        &self,
        query: UpdateSessionBehaviorQuery,
    ) -> Result<UpdateSessionBehaviorOutput, PortError> {
        let session_id = AgentSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let _session = self
            .sessions
            .find_by_id(&session_id)
            .await?
            .ok_or_else(|| PortError::Validation("session not found".into()))?;
        let input_mode = SessionInputMode::from_str_token(&query.input_mode)
            .ok_or_else(|| PortError::Validation("invalid input_mode".into()))?;
        let policy = SessionWatchdogPolicy {
            quiet_after_secs: query.quiet_after_secs,
            stop_grace_secs: query.stop_grace_secs,
            input_mode,
        };
        self.behavior.save(&session_id, policy).await?;
        Ok(UpdateSessionBehaviorOutput { policy })
    }
}
