//! [`StageHookRunnerPort`] executes stage hook shell commands.

use async_trait::async_trait;

use crate::shared::ports::PortError;
use crate::verification::ports::VerificationCommandResult;

/// Runs stage hook shell commands.
#[async_trait]
pub trait StageHookRunnerPort: Send + Sync {
    /// Executes `command` under `working_directory` with a timeout.
    async fn run_command(
        &self,
        working_directory: &str,
        command: &str,
        timeout_secs: u64,
    ) -> Result<VerificationCommandResult, PortError>;
}
