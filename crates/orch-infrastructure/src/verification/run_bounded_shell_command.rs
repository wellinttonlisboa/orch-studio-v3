//! Bounded `sh -c` execution with timeout and output capture.

use std::process::Stdio;
use std::time::Instant;

use orch_application::shared::ports::PortError;
use orch_application::verification::ports::VerificationCommandResult;
use tokio::io::AsyncReadExt;
use tokio::process::{Child, Command};
use tokio::time::{Duration, timeout};

use crate::board::utf8_truncate_limit::truncate_utf8_at_byte_limit;

const STDOUT_LIMIT: usize = 32_768;
const STDERR_LIMIT: usize = 16_384;
const SCRATCH_LEN: usize = 8_192;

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
    cmd.kill_on_drop(true);

    let limit = Duration::from_secs(timeout_secs);
    let mut child_slot: Option<Child> =
        Some(cmd.spawn().map_err(|error| PortError::Io(format!("shell spawn: {error}")))?);
    let child_ref = child_slot.as_mut().expect("child");
    let Some(mut stdout_pipe) = child_ref.stdout.take() else {
        return Err(PortError::Io("shell stdout pipe missing".into()));
    };
    let Some(mut stderr_pipe) = child_ref.stderr.take() else {
        return Err(PortError::Io("shell stderr pipe missing".into()));
    };

    let run = async {
        let (stdout_raw, stderr_raw) = tokio::join!(
            read_stream_with_limit(&mut stdout_pipe, STDOUT_LIMIT),
            read_stream_with_limit(&mut stderr_pipe, STDERR_LIMIT),
        );
        let stdout_raw = stdout_raw?;
        let stderr_raw = stderr_raw?;
        let mut child = child_slot.take().ok_or_else(|| PortError::Io("child missing".into()))?;
        let status =
            child.wait().await.map_err(|error| PortError::Io(format!("shell wait: {error}")))?;
        Ok::<_, PortError>((stdout_raw, stderr_raw, status))
    };

    match timeout(limit, Box::pin(run)).await {
        Ok(Ok((stdout_raw, stderr_raw, status))) => {
            let stdout =
                truncate_utf8_at_byte_limit(&String::from_utf8_lossy(&stdout_raw), STDOUT_LIMIT);
            let stderr =
                truncate_utf8_at_byte_limit(&String::from_utf8_lossy(&stderr_raw), STDERR_LIMIT);
            let output_hash = hash_output(&stdout, &stderr);
            Ok(VerificationCommandResult {
                exit_code: status.code().unwrap_or(-1),
                stdout,
                stderr,
                duration_ms: started.elapsed().as_millis() as i64,
                timed_out: false,
                output_hash,
            })
        }
        Ok(Err(error)) => Err(error),
        Err(_) => {
            if let Some(mut child) = child_slot.take() {
                let _ = child.kill().await;
            }
            Ok(VerificationCommandResult {
                exit_code: -1,
                stdout: String::new(),
                stderr: format!("timed out after {timeout_secs}s"),
                duration_ms: started.elapsed().as_millis() as i64,
                timed_out: true,
                output_hash: hash_output("", &format!("timeout:{timeout_secs}")),
            })
        }
    }
}

async fn read_stream_with_limit<R: AsyncReadExt + Unpin>(
    reader: &mut R,
    limit: usize,
) -> Result<Vec<u8>, PortError> {
    let mut kept = Vec::new();
    let mut scratch = [0u8; SCRATCH_LEN];
    loop {
        let read = reader
            .read(&mut scratch)
            .await
            .map_err(|error| PortError::Io(format!("stream read: {error}")))?;
        if read == 0 {
            break;
        }
        if kept.len() < limit {
            let room = limit - kept.len();
            let take = read.min(room);
            kept.extend_from_slice(&scratch[..take]);
        }
    }
    Ok(kept)
}

fn hash_output(stdout: &str, stderr: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(stdout.as_bytes());
    hasher.update(stderr.as_bytes());
    format!("{:x}", hasher.finalize())
}
