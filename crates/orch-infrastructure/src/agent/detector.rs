//! OS binary probing.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use orch_application::shared::ports::PortError;
use orch_domain::{AgentCapabilities, AgentCapabilityProfile, AgentKindSlug};
use tokio::process::Command;
use tracing::debug;

use super::binary_identity::version_output_matches;
use super::capability_prober::{CapabilityProbeKey, CapabilityProber};
use super::detection_services::DetectionServices;
use super::search_path::is_valid_executable;

const VERSION_PROBE_TIMEOUT: Duration = Duration::from_secs(3);

/// Probe outcome for a CLI binary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinaryProbe {
    /// Resolved path when valid.
    pub executable_path: Option<PathBuf>,
    /// Parsed version label.
    pub version_label: Option<String>,
    /// Whether a valid binary was found.
    pub installed: bool,
    /// Resolved capability profile.
    pub capability_profile: AgentCapabilityProfile,
}

pub(super) async fn detect_binary(
    services: &DetectionServices,
    slug: &AgentKindSlug,
    names: &[&str],
    declared: AgentCapabilities,
    probed_at: String,
) -> Result<BinaryProbe, PortError> {
    let directories = services.search_path.search_directories().await;
    let mut seen_canonical: HashSet<PathBuf> = HashSet::new();

    for name in names {
        for dir in directories.iter() {
            let candidate = dir.join(name);
            if !is_valid_executable(&candidate) {
                continue;
            }
            let Ok(canonical) = std::fs::canonicalize(&candidate) else {
                continue;
            };
            if !seen_canonical.insert(canonical.clone()) {
                continue;
            }
            if !validate_identity(slug, name, &canonical).await {
                debug!(?canonical, name, slug = slug.as_str(), "identity validation failed");
                continue;
            }
            let version_label = probe_version(&canonical).await;
            let capability_profile = resolve_capabilities(
                services,
                slug,
                &canonical,
                version_label.as_deref(),
                declared,
                probed_at.clone(),
            )
            .await?;
            debug!(?canonical, installed = true, slug = slug.as_str(), "agent probe hit");
            return Ok(BinaryProbe {
                executable_path: Some(canonical),
                version_label,
                installed: true,
                capability_profile,
            });
        }
    }

    debug!(?names, slug = slug.as_str(), "agent probe miss");
    Ok(BinaryProbe {
        executable_path: None,
        version_label: None,
        installed: false,
        capability_profile: AgentCapabilityProfile::declared_fallback(declared),
    })
}

async fn validate_identity(slug: &AgentKindSlug, binary_name: &str, executable: &Path) -> bool {
    let Some(version_line) = probe_version(executable).await else {
        return slug.as_str() == "generic";
    };
    version_output_matches(slug, &version_line, binary_name)
}

pub(super) async fn probe_version(executable: &Path) -> Option<String> {
    for args in [["--version"], ["version"]] {
        let output = tokio::time::timeout(VERSION_PROBE_TIMEOUT, async {
            Command::new(executable)
                .args(args)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .kill_on_drop(true)
                .output()
                .await
        })
        .await
        .ok()
        .and_then(Result::ok)?;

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

async fn resolve_capabilities(
    services: &DetectionServices,
    slug: &AgentKindSlug,
    executable: &Path,
    version_label: Option<&str>,
    declared: AgentCapabilities,
    probed_at: String,
) -> Result<AgentCapabilityProfile, PortError> {
    if let Some(key) = CapabilityProbeKey::from_binary(executable, version_label) {
        if let Some(cached) = services.capability_cache.get(&key).await {
            return Ok(cached);
        }
        let profile =
            CapabilityProber::probe(&executable.to_path_buf(), slug, declared, probed_at.clone())
                .await?;
        services.capability_cache.put(key, profile.clone(), probed_at).await;
        return Ok(profile);
    }
    CapabilityProber::probe(&executable.to_path_buf(), slug, declared, probed_at).await
}
