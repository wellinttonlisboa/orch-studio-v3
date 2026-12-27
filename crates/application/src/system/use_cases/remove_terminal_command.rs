//! Take the command of Code Studio out of the terminal.

use super::get_terminal_command::{GetTerminalCommandHandler, TerminalCommandStatus};
use crate::shared::ports::PortError;
use crate::system::ports::TerminalCommand;

/// Removes the command.
pub struct RemoveTerminalCommandHandler<'a> {
    command: &'a dyn TerminalCommand,
}

impl<'a> RemoveTerminalCommandHandler<'a> {
    /// Creates the handler.
    pub const fn new(command: &'a dyn TerminalCommand) -> Self {
        Self { command }
    }

    /// Runs the use case.
    pub async fn handle(&self) -> Result<TerminalCommandStatus, PortError> {
        self.command.remove().await?;
        Ok(GetTerminalCommandHandler::new(self.command).handle().await)
    }
}
