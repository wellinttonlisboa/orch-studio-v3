//! OS [`EnvironmentProbe`] adapter.

use std::path::Path;
use std::process::Stdio;

use orch_application::doctor::ports::{EnvironmentProbe, GitProbeResult};
use orch_application::shared::ports::PortError;
/// Probes git and filesystem writability via async subprocesses and I/O.
#[derive(Debug, Default, Clone, Copy)]
pub struct OsEnvironmentProbe;

impl OsEnvironmentProbe {
    async fn which_git() -> Result<GitProbeResult, PortError> {
        let output = tokio::task::spawn_blocking(|| {
            std::process::Command::new("git")
                .arg("--version")
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .output()
        })
        .await
        .map_err(|e| PortError::Io(format!("spawn_blocking git: {e}")))?
        .map_err(|e| PortError::Io(format!("git --version: {e}")))?;

        if output.status.success() {
            let path = which_executable("git").await?;
            Ok(GitProbeResult { available: true, executable_path: path })
        } else {
            Ok(GitProbeResult { available: false, executable_path: None })
        }
    }

    async fn write_probe(dir: &Path) -> Result<bool, PortError> {
        let probe_name = format!(".orch_doctor_probe_{}", std::process::id());
        let target = dir.join(probe_name);
        let ok = tokio::fs::write(&target, b"ok").await.is_ok();
        if ok {
            let _ = tokio::fs::remove_file(&target).await;
        }
        Ok(ok)
    }
}

async fn which_executable(name: &str) -> Result<Option<String>, PortError> {
    let name = name.to_owned();
    tokio::task::spawn_blocking(move || {
        let path = std::env::var_os("PATH").unwrap_or_default();
        for segment in std::env::split_paths(&path) {
            let candidate = segment.join(&name);
            if candidate.is_file() {
                return Ok(Some(candidate.to_string_lossy().into_owned()));
            }
        }
        Ok(None)
    })
    .await
    .map_err(|e| PortError::Io(format!("spawn_blocking which: {e}")))?
}

#[async_trait::async_trait]
impl EnvironmentProbe for OsEnvironmentProbe {
    async fn probe_git(&self) -> Result<GitProbeResult, PortError> {
        Self::which_git().await
    }

    async fn probe_temp_writable(&self) -> Result<bool, PortError> {
        let dir = std::env::temp_dir();
        Self::write_probe(&dir).await
    }

    async fn probe_cwd_writable(&self) -> Result<bool, PortError> {
        let dir = std::env::current_dir().map_err(|e| PortError::Io(format!("cwd: {e}")))?;
        Self::write_probe(&dir).await
    }
}
