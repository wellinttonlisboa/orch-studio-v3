//! [`StopTerminalSessionHandler`].

use crate::shared::ports::PortError;
use crate::terminal::ports::{PtyRunner, TerminalSessionStore};
use orch_domain::TerminalSessionId;

/// Stops a PTY session.
pub struct StopTerminalSessionQuery {
    pub session_id: String,
}

/// Stops a running PTY session.
pub struct StopTerminalSessionHandler<'a> {
    pty: &'a dyn PtyRunner,
    store: &'a dyn TerminalSessionStore,
}

impl<'a> StopTerminalSessionHandler<'a> {
    #[must_use]
    pub fn new(pty: &'a dyn PtyRunner, store: &'a dyn TerminalSessionStore) -> Self {
        Self { pty, store }
    }

    pub async fn handle(&self, query: StopTerminalSessionQuery) -> Result<(), PortError> {
        let id = TerminalSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.pty.stop(&id).await?;
        if let Some(mut session) = self.store.get(&id).await? {
            session.mark_exited(0);
            self.store.update(&session).await?;
        }
        Ok(())
    }
}
