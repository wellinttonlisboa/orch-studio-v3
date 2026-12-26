//! [`EnvironmentProbe`] host environment checks.

use async_trait::async_trait;

use crate::shared::ports::PortError;

/// Result of probing for the `git` binary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitProbeResult {
    /// Whether `git` was found on PATH.
    pub available: bool,
    /// Resolved path when available.
    pub executable_path: Option<String>,
}

/// OS-level environment probes for global doctor checks.
#[async_trait]
pub trait EnvironmentProbe: Send + Sync {
    /// Locates the git CLI.
    async fn probe_git(&self) -> Result<GitProbeResult, PortError>;

    /// Whether a scratch write succeeds in the temp directory.
    async fn probe_temp_writable(&self) -> Result<bool, PortError>;

    /// Host OS family (`linux`, `windows`, …).
    fn host_os(&self) -> &'static str;

    /// Host CPU architecture (`x86_64`, `aarch64`, …).
    fn host_arch(&self) -> &'static str;
}
