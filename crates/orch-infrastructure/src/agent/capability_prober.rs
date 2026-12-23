//! Parses CLI `--help` to infer capabilities.

use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use orch_application::shared::ports::PortError;
use orch_domain::{AgentCapabilities, AgentCapabilityProfile, AgentKindSlug, CapabilitySource};
use serde::{Deserialize, Serialize};
use tokio::process::Command;
use tracing::debug;

const PROBE_TIMEOUT: Duration = Duration::from_secs(3);

/// Cache key for probed capabilities.
#[derive(Debug, Clone, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityProbeKey {
    /// Canonical executable path.
    pub canonical_path: String,
    /// File mtime (unix secs).
    pub mtime_unix: u64,
    /// File size bytes.
    pub size_bytes: u64,
    /// Parsed `--version` label.
    pub version_label: Option<String>,
}

impl CapabilityProbeKey {
    /// Builds a cache key from binary metadata.
    #[must_use]
    pub fn from_binary(path: &std::path::Path, version_label: Option<&str>) -> Option<Self> {
        let canonical = std::fs::canonicalize(path).ok()?;
        let meta = std::fs::metadata(&canonical).ok()?;
        Some(Self {
            canonical_path: canonical.display().to_string(),
            mtime_unix: meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs()),
            size_bytes: meta.len(),
            version_label: version_label.map(str::to_owned),
        })
    }
}

/// Probes dynamic capabilities from help text.
pub struct CapabilityProber;

impl CapabilityProber {
    /// Infers capabilities from `--help` (falls back to declared defaults).
    pub async fn probe(
        executable: &PathBuf,
        slug: &AgentKindSlug,
        declared: AgentCapabilities,
        probed_at: String,
    ) -> Result<AgentCapabilityProfile, PortError> {
        let Ok(Ok(help)) = tokio::time::timeout(PROBE_TIMEOUT, fetch_help(executable)).await else {
            debug!(slug = slug.as_str(), "capability probe timed out; using defaults");
            return Ok(AgentCapabilityProfile::new(
                declared,
                CapabilitySource::DeclaredFallback,
                Some(probed_at),
            ));
        };
        let Some(help) = help else {
            debug!(slug = slug.as_str(), "capability probe failed; using defaults");
            return Ok(AgentCapabilityProfile::new(
                declared,
                CapabilitySource::DeclaredFallback,
                Some(probed_at),
            ));
        };
        let inferred = infer_from_help(&help, declared);
        Ok(AgentCapabilityProfile::new(inferred, CapabilitySource::Probed, Some(probed_at)))
    }
}

async fn fetch_help(executable: &PathBuf) -> std::io::Result<Option<String>> {
    let output = Command::new(executable)
        .arg("--help")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .output()
        .await?;
    if !output.status.success() {
        return Ok(None);
    }
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    if text.trim().is_empty() {
        text = String::from_utf8_lossy(&output.stderr).into_owned();
    }
    if text.trim().is_empty() {
        return Ok(None);
    }
    Ok(Some(text))
}

fn infer_from_help(help: &str, declared: AgentCapabilities) -> AgentCapabilities {
    let lower = help.to_ascii_lowercase();
    let mut caps = declared;
    if mentions(&lower, &["--stream", "stream", "json", "--json"]) {
        caps |= AgentCapabilities::TOKEN_STREAM;
    }
    if mentions(&lower, &["--print", "non-interactive", "headless", "-p "]) {
        caps |= AgentCapabilities::HEADLESS;
    }
    if mentions(&lower, &["mcp", "model context protocol"]) {
        caps |= AgentCapabilities::MCP;
    }
    if mentions(&lower, &["hook", "lifecycle"]) {
        caps |= AgentCapabilities::HOOKS;
    }
    if mentions(&lower, &["terminal", "tty", "pty"]) {
        caps |= AgentCapabilities::TERMINAL;
    }
    if mentions(&lower, &["rules", "rule-sync", ".cursor"]) {
        caps |= AgentCapabilities::RULE_SYNC;
    }
    caps
}

fn mentions(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| haystack.contains(n))
}

#[cfg(test)]
mod tests {
    use super::{CapabilityProber, fetch_help, infer_from_help};
    use orch_domain::{AgentCapabilities, AgentKindSlug, CapabilitySource};
    use std::os::unix::fs::PermissionsExt;
    use tempfile::TempDir;

    #[test]
    fn infers_flags_from_help_text() {
        let caps =
            infer_from_help("Run with --json and --mcp support", AgentCapabilities::HEADLESS);
        assert!(caps.contains(AgentCapabilities::TOKEN_STREAM));
        assert!(caps.contains(AgentCapabilities::MCP));
    }

    #[tokio::test]
    async fn failed_help_exit_yields_fallback_without_caching() {
        let dir = TempDir::new().expect("tempdir");
        let path = dir.path().join("fail-help");
        std::fs::write(&path, "#!/bin/sh\nexit 1\n").expect("write");
        let mut perms = std::fs::metadata(&path).expect("meta").permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&path, perms).expect("chmod");
        let help = fetch_help(&path).await.expect("run");
        assert!(help.is_none());
        let slug = AgentKindSlug::new("codex_cli").expect("slug");
        let profile = CapabilityProber::probe(
            &path,
            &slug,
            AgentCapabilities::HEADLESS,
            "2020-01-01T00:00:00Z".to_owned(),
        )
        .await
        .expect("probe");
        assert_eq!(profile.source(), CapabilitySource::DeclaredFallback);
        assert_eq!(profile.probed_at(), Some("2020-01-01T00:00:00Z"));
    }
}
