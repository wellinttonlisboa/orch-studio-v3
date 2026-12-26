//! Tokio [`VerificationRunnerPort`] adapter.

use orch_application::shared::ports::PortError;
use orch_application::verification::ports::{VerificationCommandResult, VerificationRunnerPort};

use super::run_bounded_shell_command::run_bounded_shell_command;

enum RunnerMode {
    Live,
    StubPassing,
}

/// Runs verification gate commands in the project or worktree directory.
pub struct TokioVerificationRunner {
    mode: RunnerMode,
}

impl TokioVerificationRunner {
    #[must_use]
    pub fn new() -> Self {
        let stub = std::env::var_os("ORCH_VERIFICATION_STUB").is_some();
        Self { mode: if stub { RunnerMode::StubPassing } else { RunnerMode::Live } }
    }

    #[must_use]
    pub const fn stub_for_tests() -> Self {
        Self { mode: RunnerMode::StubPassing }
    }
}

impl Default for TokioVerificationRunner {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl VerificationRunnerPort for TokioVerificationRunner {
    async fn run_command(
        &self,
        working_directory: &str,
        command: &str,
        timeout_secs: u64,
    ) -> Result<VerificationCommandResult, PortError> {
        let stub = matches!(self.mode, RunnerMode::StubPassing);
        Box::pin(run_bounded_shell_command(working_directory, command, timeout_secs, stub)).await
    }
}
