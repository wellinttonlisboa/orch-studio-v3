//! Changes the size of a terminal.

use domain::TerminalSessionId;

use crate::shared::ports::PortError;
use crate::terminal::ports::Terminals;

/// The new size, in characters.
pub struct ResizeTerminalQuery {
    pub id: String,
    pub rows: u16,
    pub cols: u16,
}

/// Fits a terminal in its place on the screen.
pub struct ResizeTerminalHandler<'a> {
    terminals: &'a dyn Terminals,
}

impl<'a> ResizeTerminalHandler<'a> {
    #[must_use]
    pub const fn new(terminals: &'a dyn Terminals) -> Self {
        Self { terminals }
    }

    pub async fn handle(&self, query: ResizeTerminalQuery) -> Result<(), PortError> {
        let id = TerminalSessionId::new(query.id).map_err(PortError::rejected)?;
        self.terminals.resize(&id, query.rows, query.cols).await
    }
}
