//! [`VerificationRunnerPort`] executes gate commands in a workspace directory.

use async_trait::async_trait;

use crate::shared::ports::PortError;

/// Bounded result from one verification shell invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationCommandResult {
    /// Process exit code when not timed out.
    pub exit_code: i32,
    /// Captured stdout (truncated by adapter).
    pub stdout: String,
    /// Captured stderr (truncated by adapter).
    pub stderr: String,
    /// Wall-clock duration in milliseconds.
    pub duration_ms: i64,
    /// Whether the per-attempt timeout fired.
    pub timed_out: bool,
    /// Stable fingerprint of combined stdout and stderr.
    pub output_hash: String,
}

/// Runs verification gate shell commands.
#[async_trait]
pub trait VerificationRunnerPort: Send + Sync {
    /// Executes `command` under `working_directory` with a timeout.
    async fn run_command(
        &self,
        working_directory: &str,
        command: &str,
        timeout_secs: u64,
    ) -> Result<VerificationCommandResult, PortError>;
}
