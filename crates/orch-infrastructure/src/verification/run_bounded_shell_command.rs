//! Bounded `sh -c` execution with timeout and output capture.

use std::process::Stdio;
use std::time::Instant;

use orch_application::shared::ports::PortError;
use orch_application::verification::ports::VerificationCommandResult;
use tokio::process::Command;
use tokio::time::{Duration, timeout};

use crate::board::utf8_truncate_limit::truncate_utf8_at_byte_limit;

const STDOUT_LIMIT: usize = 32_768;
const STDERR_LIMIT: usize = 16_384;

/// Executes a shell command with timeout and bounded output capture.
pub async fn run_bounded_shell_command(
    working_directory: &str,
    command: &str,
    timeout_secs: u64,
    stub_pass: bool,
) -> Result<VerificationCommandResult, PortError> {
    let started = Instant::now();
    if stub_pass {
        let stdout = "stub: command passed".to_owned();
        let output_hash = hash_output(&stdout, "");
        return Ok(VerificationCommandResult {
            exit_code: 0,
            stdout,
            stderr: String::new(),
            duration_ms: started.elapsed().as_millis() as i64,
            timed_out: false,
            output_hash,
        });
    }
    let mut cmd = Command::new("sh");
    cmd.arg("-c").arg(command);
    cmd.current_dir(working_directory);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let limit = Duration::from_secs(timeout_secs);
    let output = match timeout(limit, cmd.output()).await {
        Ok(Ok(output)) => output,
        Ok(Err(error)) => return Err(PortError::Io(format!("shell command: {error}"))),
        Err(_) => {
            return Ok(VerificationCommandResult {
                exit_code: -1,
                stdout: String::new(),
                stderr: format!("timed out after {timeout_secs}s"),
                duration_ms: started.elapsed().as_millis() as i64,
                timed_out: true,
                output_hash: hash_output("", &format!("timeout:{timeout_secs}")),
            });
        }
    };
    let stdout =
        truncate_utf8_at_byte_limit(&String::from_utf8_lossy(&output.stdout), STDOUT_LIMIT);
    let stderr =
        truncate_utf8_at_byte_limit(&String::from_utf8_lossy(&output.stderr), STDERR_LIMIT);
    let output_hash = hash_output(&stdout, &stderr);
    Ok(VerificationCommandResult {
        exit_code: output.status.code().unwrap_or(-1),
        stdout,
        stderr,
        duration_ms: started.elapsed().as_millis() as i64,
        timed_out: false,
        output_hash,
    })
}

fn hash_output(stdout: &str, stderr: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(stdout.as_bytes());
    hasher.update(stderr.as_bytes());
    format!("{:x}", hasher.finalize())
}
