//! [`TerminalCommand`] outbound port.

use async_trait::async_trait;
use domain::CommandName;

use crate::shared::ports::PortError;

/// What the terminal of the person finds by a name.
#[derive(Debug, Clone, Default)]
pub struct TerminalView {
    /// Another program that answers first.
    pub other_program: Option<String>,
    /// Whether the terminal looks in the folder where the command goes.
    pub folder_on_path: bool,
}

/// The command of Code Studio in the terminal of the person.
#[async_trait]
pub trait TerminalCommand: Send + Sync {
    /// Whether this system can have it.
    fn supported(&self) -> bool;

    /// Name that it is installed by.
    async fn installed(&self) -> Option<CommandName>;

    /// Where it is, or would be, by a name.
    fn place(&self, name: &CommandName) -> String;

    /// Line that makes the terminal look in its folder.
    fn path_line(&self) -> String;

    /// Asks the shell of the person, which may take a moment.
    async fn look(&self, name: &CommandName) -> TerminalView;

    /// Installs it by this name and no other. Never replaces another program.
    async fn install(&self, name: &CommandName) -> Result<(), PortError>;

    /// Takes it away.
    async fn remove(&self) -> Result<(), PortError>;
}
