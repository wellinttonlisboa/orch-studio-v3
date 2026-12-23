//! OS-level binary resolution and version probing.

use std::path::PathBuf;
use std::process::Stdio;

use orch_application::ports::PortError;
use tokio::process::Command;
use tracing::debug;

/// Result of probing a CLI on the host PATH.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinaryProbe {
    /// Resolved path when found.
    pub executable_path: Option<PathBuf>,
    /// Trimmed stdout from `--version` (or `version` subcommand) when available.
    pub version: Option<String>,
    /// Whether the primary binary exists on PATH.
    pub installed: bool,
}

/// Locates `binary_names` on PATH (first match wins).
pub fn resolve_executable(binary_names: &[&str]) -> Option<PathBuf> {
    for name in binary_names {
        if let Ok(path) = which::which(name) {
            return Some(path);
        }
    }
    None
}

/// Probes version by invoking `--version` then `version`.
pub async fn probe_version(executable: &PathBuf) -> Option<String> {
    for args in [["--version"], ["version"]] {
        let output = Command::new(executable)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .ok()?;
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let line = stdout.lines().next()?.trim();
            if !line.is_empty() {
                return Some(line.to_owned());
            }
        }
    }
    None
}

/// Full detection for the given binary name candidates.
pub async fn detect_binary(binary_names: &[&str]) -> Result<BinaryProbe, PortError> {
    let executable_path = resolve_executable(binary_names);
    let installed = executable_path.is_some();
    let version = match &executable_path {
        Some(path) => probe_version(path).await,
        None => None,
    };

    debug!(
        binaries = ?binary_names,
        installed,
        path = ?executable_path,
        "agent binary probe"
    );

    Ok(BinaryProbe { executable_path, version, installed })
}
