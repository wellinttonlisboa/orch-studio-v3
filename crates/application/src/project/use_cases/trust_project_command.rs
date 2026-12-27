//! [`TrustProjectCommandHandler`].

use domain::ProjectId;

use crate::project::ports::{ProjectRepository, TrustedCommands};
use crate::shared::ports::PortError;

/// A command that a person read and lets run.
#[derive(Debug, Clone)]
pub struct TrustProjectCommandCommand {
    /// Project of the command.
    pub project_id: String,
    /// The whole text that the person saw.
    pub command: String,
}

/// Lets a command that came with the repository run on this computer.
pub struct TrustProjectCommandHandler<'a> {
    projects: &'a dyn ProjectRepository,
    trusted: &'a dyn TrustedCommands,
}

impl<'a> TrustProjectCommandHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        trusted: &'a dyn TrustedCommands,
    ) -> Self {
        Self { projects, trusted }
    }

    /// Runs the use case.
    pub async fn handle(&self, command: TrustProjectCommandCommand) -> Result<(), PortError> {
        let project_id = ProjectId::new(command.project_id).map_err(PortError::rejected)?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::missing("project.not_found", ""));
        }
        self.trusted.trust(&project_id, &command.command).await
    }
}
