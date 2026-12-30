//! Git CLI helper for registry clones.

use std::path::Path;
use std::process::Stdio;

use application::shared::ports::PortError;
use tokio::process::Command;

/// Runs `git` in `cwd` and returns stdout.
pub async fn git(cwd: Option<&Path>, args: &[&str]) -> Result<String, PortError> {
    let mut command = Command::new("git");
    command
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("LC_ALL", "C")
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }
    let output = command.output().await.map_err(|e| PortError::Git(format!("spawn git: {e}")))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(PortError::Git(format!("git {}: {stderr}", args.join(" "))));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}
