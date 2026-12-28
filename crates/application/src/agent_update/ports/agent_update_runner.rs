//! [`AgentUpdateRunner`].

use async_trait::async_trait;
use domain::{AgentUpdateCommand, AgentUpdateFailure};

/// Runs the command of an update until it ends.
#[async_trait]
pub trait AgentUpdateRunner: Send + Sync {
    /// Tells each line that it writes.
    async fn run(
        &self,
        command: &AgentUpdateCommand,
        tell: &(dyn Fn(String) + Send + Sync),
    ) -> Result<(), AgentUpdateFailure>;
}
