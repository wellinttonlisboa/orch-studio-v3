//! [`TrustedCommands`].

use async_trait::async_trait;
use domain::ProjectId;

use crate::shared::ports::PortError;

/// Commands of the repository that a person let run on this computer. Another text of the same
/// command is another command.
#[async_trait]
pub trait TrustedCommands: Send + Sync {
    /// Lets a command run in a project.
    async fn trust(&self, project_id: &ProjectId, command: &str) -> Result<(), PortError>;

    /// Which of the commands may run, in the same order.
    async fn are_trusted(
        &self,
        project_id: &ProjectId,
        commands: &[String],
    ) -> Result<Vec<bool>, PortError>;
}
