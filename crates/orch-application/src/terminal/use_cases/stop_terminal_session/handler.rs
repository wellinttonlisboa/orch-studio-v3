//! [`StopTerminalSessionHandler`].

use orch_domain::TerminalSessionId;

use super::query::StopTerminalSessionQuery;
use crate::shared::ports::PortError;
use crate::terminal::ports::PtyRunner;

/// Terminates a PTY session.
pub struct StopTerminalSessionHandler<'a> {
    pty: &'a dyn PtyRunner,
}

impl<'a> StopTerminalSessionHandler<'a> {
    #[must_use]
    pub const fn new(pty: &'a dyn PtyRunner) -> Self {
        Self { pty }
    }

    pub async fn handle(&self, query: StopTerminalSessionQuery) -> Result<(), PortError> {
        let id = TerminalSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.pty.stop(&id).await
    }
}
