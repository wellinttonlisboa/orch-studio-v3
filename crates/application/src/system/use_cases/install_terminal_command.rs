//! Put the command of Code Studio in the terminal.

use domain::CommandName;

use super::get_terminal_command::{GetTerminalCommandHandler, TerminalCommandStatus};
use crate::agent::flow_hook_command::flow_check_command;
use crate::agent::ports::AgentRegistry;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::system::ports::TerminalCommand;

/// Installs the command by a name.
pub struct InstallTerminalCommandQuery {
    /// Name to call it by.
    pub name: String,
}

/// Installs the command and has the hooks of every project call it by its name.
pub struct InstallTerminalCommandHandler<'a> {
    command: &'a dyn TerminalCommand,
    projects: &'a dyn ProjectRepository,
    agents: &'a dyn AgentRegistry,
}

impl<'a> InstallTerminalCommandHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        command: &'a dyn TerminalCommand,
        projects: &'a dyn ProjectRepository,
        agents: &'a dyn AgentRegistry,
    ) -> Self {
        Self { command, projects, agents }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: InstallTerminalCommandQuery,
    ) -> Result<TerminalCommandStatus, PortError> {
        let name = CommandName::new(&query.name).map_err(PortError::rejected)?;
        if !self.command.supported() {
            return Err(PortError::invalid("command.unsupported", ""));
        }
        if let Some(path) = self.command.look(&name).await.other_program {
            return Err(PortError::Refused { code: "command.name_taken", subject: path });
        }
        self.command.install(&name).await?;
        self.rename_in_hooks(&name).await?;
        Ok(GetTerminalCommandHandler::new(self.command).handle().await)
    }

    /// Only where the hooks already are. A project that fails does not stop the others.
    async fn rename_in_hooks(&self, name: &CommandName) -> Result<(), PortError> {
        let mut outcome = Ok(());
        for project in self.projects.list().await? {
            let line = flow_check_command(project.id(), name);
            for installer in self.agents.hook_installers() {
                if installer.inspect_hooks(project.path()).await.unwrap_or(false)
                    && let Err(error) = installer.install_hooks(project.path(), &line).await
                {
                    outcome = Err(error);
                }
            }
        }
        outcome
    }
}
