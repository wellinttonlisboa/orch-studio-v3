//! [`ResizeTerminalHandler`].

use crate::shared::ports::PortError;
use crate::terminal::ports::PtyRunner;
use orch_domain::TerminalSessionId;

/// Resizes a PTY grid.
pub struct ResizeTerminalQuery {
    pub session_id: String,
    pub rows: u16,
    pub cols: u16,
}

/// Resizes a running PTY.
pub struct ResizeTerminalHandler<'a> {
    pty: &'a dyn PtyRunner,
}

impl<'a> ResizeTerminalHandler<'a> {
    #[must_use]
    pub const fn new(pty: &'a dyn PtyRunner) -> Self {
        Self { pty }
    }

    pub async fn handle(&self, query: ResizeTerminalQuery) -> Result<(), PortError> {
        let id = TerminalSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.pty.resize(&id, query.rows, query.cols).await
    }
}
