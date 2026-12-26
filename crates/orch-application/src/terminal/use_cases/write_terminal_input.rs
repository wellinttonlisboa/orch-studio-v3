//! [`WriteTerminalInputHandler`].

use crate::shared::ports::PortError;
use crate::terminal::ports::PtyRunner;
use orch_domain::TerminalSessionId;

/// Writes PTY stdin bytes.
pub struct WriteTerminalInputQuery {
    pub session_id: String,
    pub data: Vec<u8>,
}

/// Writes raw input to a running PTY.
pub struct WriteTerminalInputHandler<'a> {
    pty: &'a dyn PtyRunner,
}

impl<'a> WriteTerminalInputHandler<'a> {
    #[must_use]
    pub const fn new(pty: &'a dyn PtyRunner) -> Self {
        Self { pty }
    }

    pub async fn handle(&self, query: WriteTerminalInputQuery) -> Result<(), PortError> {
        let id = TerminalSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.pty.write_input(&id, &query.data).await
    }
}
