//! OS binary probing.

use std::path::PathBuf;
use std::process::Stdio;

use orch_application::shared::ports::PortError;
use tokio::process::Command;
use tracing::debug;

/// Probe outcome for a CLI binary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct BinaryProbe {
    pub(super) executable_path: Option<PathBuf>,
    pub(super) version_label: Option<String>,
    pub(super) installed: bool,
}

pub(super) fn resolve_executable(names: &[&str]) -> Option<PathBuf> {
    for name in names {
        if let Ok(path) = which::which(name) {
            return Some(path);
        }
    }
    None
}

pub(super) async fn probe_version(executable: &PathBuf) -> Option<String> {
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

pub(super) async fn detect_binary(names: &[&str]) -> Result<BinaryProbe, PortError> {
    let executable_path = resolve_executable(names);
    let installed = executable_path.is_some();
    let version_label = match &executable_path {
        Some(path) => probe_version(path).await,
        None => None,
    };
    debug!(?names, installed, path = ?executable_path, "agent probe");
    Ok(BinaryProbe { executable_path, version_label, installed })
}
