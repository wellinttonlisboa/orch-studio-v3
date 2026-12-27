//! How the command of Code Studio stands in the terminal.

use domain::{CommandName, CommandState};

use super::get_system_health::WORKSPACE_VERSION;
use crate::system::ports::{TerminalCommand, TerminalView};

/// The command and what is left to do.
#[derive(Debug, Clone)]
pub struct TerminalCommandStatus {
    /// Name that it has, or would have.
    pub name: CommandName,
    /// How it stands.
    pub state: CommandState,
    /// Where it is, or would be.
    pub place: String,
    /// Program that already has the name.
    pub other_program: Option<String>,
    /// Line that makes the terminal find it.
    pub path_line: String,
    /// Version of Code Studio.
    pub version: String,
}

/// Looks at the command.
pub struct GetTerminalCommandHandler<'a> {
    command: &'a dyn TerminalCommand,
}

impl<'a> GetTerminalCommandHandler<'a> {
    /// Creates the handler.
    pub const fn new(command: &'a dyn TerminalCommand) -> Self {
        Self { command }
    }

    /// Runs the use case.
    pub async fn handle(&self) -> TerminalCommandStatus {
        let installed = self.command.installed().await;
        let name = installed.clone().unwrap_or_default();
        let supported = self.command.supported();
        let view = if supported { self.command.look(&name).await } else { TerminalView::default() };
        let state = if supported {
            let taken = view.other_program.is_some();
            CommandState::of(installed.is_some(), taken, view.folder_on_path)
        } else {
            CommandState::Unsupported
        };
        TerminalCommandStatus {
            place: self.command.place(&name),
            path_line: self.command.path_line(),
            other_program: view.other_program,
            version: WORKSPACE_VERSION.to_owned(),
            state,
            name,
        }
    }
}
