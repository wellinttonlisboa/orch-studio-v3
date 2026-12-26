//! Tokio [`VerificationRunnerPort`] adapter.

use orch_application::shared::ports::PortError;
use orch_application::verification::ports::{VerificationCommandResult, VerificationRunnerPort};

use super::run_bounded_shell_command::run_bounded_shell_command;

/// Runs verification gate commands in the project or worktree directory.
pub struct TokioVerificationRunner;

#[async_trait::async_trait]
impl VerificationRunnerPort for TokioVerificationRunner {
    async fn run_command(
        &self,
        working_directory: &str,
        command: &str,
        timeout_secs: u64,
    ) -> Result<VerificationCommandResult, PortError> {
        Box::pin(run_bounded_shell_command(working_directory, command, timeout_secs)).await
    }
}
