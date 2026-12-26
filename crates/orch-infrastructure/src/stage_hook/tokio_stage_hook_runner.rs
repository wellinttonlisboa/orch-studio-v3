//! Tokio [`StageHookRunnerPort`] adapter.

use orch_application::shared::ports::PortError;
use orch_application::stage_hook::ports::StageHookRunnerPort;
use orch_application::verification::ports::VerificationCommandResult;

use crate::verification::run_bounded_shell_command::run_bounded_shell_command;

enum RunnerMode {
    Live,
    StubPassing,
}

pub struct TokioStageHookRunner {
    mode: RunnerMode,
}

impl TokioStageHookRunner {
    #[must_use]
    pub fn new() -> Self {
        let stub = std::env::var_os("ORCH_STAGE_HOOK_STUB").is_some();
        Self { mode: if stub { RunnerMode::StubPassing } else { RunnerMode::Live } }
    }

    #[must_use]
    pub const fn stub_for_tests() -> Self {
        Self { mode: RunnerMode::StubPassing }
    }
}

impl Default for TokioStageHookRunner {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl StageHookRunnerPort for TokioStageHookRunner {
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
