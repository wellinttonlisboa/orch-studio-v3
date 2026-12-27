//! Types into a terminal.

use domain::TerminalSessionId;

use crate::shared::ports::PortError;
use crate::terminal::ports::Terminals;

/// What was typed, as the terminal sends it.
pub struct WriteTerminalInputQuery {
    pub id: String,
    pub data: Vec<u8>,
}

/// Sends what a person types to the program of a terminal.
pub struct WriteTerminalInputHandler<'a> {
    terminals: &'a dyn Terminals,
}

impl<'a> WriteTerminalInputHandler<'a> {
    #[must_use]
    pub const fn new(terminals: &'a dyn Terminals) -> Self {
        Self { terminals }
    }

    pub async fn handle(&self, query: WriteTerminalInputQuery) -> Result<(), PortError> {
        let id = TerminalSessionId::new(query.id).map_err(PortError::rejected)?;
        self.terminals.write(&id, &query.data).await
    }
}
