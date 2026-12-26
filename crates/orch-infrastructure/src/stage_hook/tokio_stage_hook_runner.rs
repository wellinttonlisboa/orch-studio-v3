//! Tokio [`StageHookRunnerPort`] adapter.

use orch_application::shared::ports::PortError;
use orch_application::stage_hook::ports::StageHookRunnerPort;
use orch_application::verification::ports::VerificationCommandResult;

use crate::verification::run_bounded_shell_command::run_bounded_shell_command;

/// Runs stage hook commands in the project or worktree directory.
pub struct TokioStageHookRunner;

#[async_trait::async_trait]
impl StageHookRunnerPort for TokioStageHookRunner {
    async fn run_command(
        &self,
        working_directory: &str,
        command: &str,
        timeout_secs: u64,
    ) -> Result<VerificationCommandResult, PortError> {
        Box::pin(run_bounded_shell_command(working_directory, command, timeout_secs)).await
    }
}
