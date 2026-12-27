//! Closes a terminal.

use domain::TerminalSessionId;

use crate::shared::ports::PortError;
use crate::terminal::ports::Terminals;

/// Stops what works in a terminal, and forgets it.
pub struct CloseTerminalHandler<'a> {
    terminals: &'a dyn Terminals,
}

impl<'a> CloseTerminalHandler<'a> {
    #[must_use]
    pub const fn new(terminals: &'a dyn Terminals) -> Self {
        Self { terminals }
    }

    pub async fn handle(&self, id: String) -> Result<(), PortError> {
        let id = TerminalSessionId::new(id).map_err(PortError::rejected)?;
        self.terminals.close(&id).await
    }
}
