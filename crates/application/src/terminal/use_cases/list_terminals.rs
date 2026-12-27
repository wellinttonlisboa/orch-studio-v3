//! Lists the terminals.

use domain::OpenTerminal;

use crate::shared::ports::PortError;
use crate::terminal::ports::Terminals;

/// Gives the terminals that nobody closed, oldest first.
pub struct ListTerminalsHandler<'a> {
    terminals: &'a dyn Terminals,
}

impl<'a> ListTerminalsHandler<'a> {
    #[must_use]
    pub const fn new(terminals: &'a dyn Terminals) -> Self {
        Self { terminals }
    }

    pub async fn handle(&self) -> Result<Vec<OpenTerminal>, PortError> {
        self.terminals.list().await
    }
}
