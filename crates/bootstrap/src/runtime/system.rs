//! Code Studio on the computer of the person.

use super::Runtime;
use super::foundation::Foundation;
use application::shared::ports::PortError;
use application::system::Closing;
use application::system::ports::{LocalPrograms, TerminalCommand};
use infrastructure::system::{LinkedTerminalCommand, SearchPathPrograms};
use std::sync::Arc;

/// Programs and the command of the terminal.
pub(super) struct SystemPorts {
    pub(super) programs: Arc<dyn LocalPrograms>,
    pub(super) command: Arc<dyn TerminalCommand>,
    pub(super) closing: Arc<Closing>,
}

impl SystemPorts {
    pub(super) fn wire(base: &Foundation) -> Result<Self, PortError> {
        let command = if base.isolated {
            LinkedTerminalCommand::inside(&base.config_dir)?
        } else {
            LinkedTerminalCommand::of_the_person()?
        };
        Ok(Self {
            programs: Arc::new(SearchPathPrograms),
            command: Arc::new(command),
            closing: Arc::default(),
        })
    }
}

impl Runtime {
    /// Whether the app only waits for its agents to end.
    #[must_use]
    pub fn closing(&self) -> &Closing {
        &self.system.closing
    }

    /// Programs of this computer.
    #[must_use]
    pub fn local_programs(&self) -> &dyn LocalPrograms {
        self.system.programs.as_ref()
    }

    /// The command of Code Studio in the terminal.
    #[must_use]
    pub fn terminal_command(&self) -> &dyn TerminalCommand {
        self.system.command.as_ref()
    }
}
