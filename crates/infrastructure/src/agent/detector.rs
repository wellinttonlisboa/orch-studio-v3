//! OS binary probing.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use application::shared::ports::PortError;
use domain::{AgentCapabilities, AgentCapabilityProfile, AgentKindSlug, CapabilitySource};
use tokio::process::Command;
use tracing::debug;

use super::binary_identity::version_output_matches;
use super::capability_prober::{CapabilityProbeKey, CapabilityProber};
use super::detection_services::DetectionServices;
use super::search_path::is_valid_executable;

/// Some CLIs load everything before they say their version.
const VERSION_PROBE_TIMEOUT: Duration = Duration::from_secs(10);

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
            let Some(version_label) = probe_version(&canonical).await else {
                if slug.as_str() == "generic" {
                    continue;
                }
                debug!(?canonical, name, slug = slug.as_str(), "missing version output");
                continue;
            };
            if !version_output_matches(slug, &version_label, name) {
                debug!(?canonical, name, slug = slug.as_str(), "identity validation failed");
                continue;
            }
            let capability_profile = resolve_capabilities(
                services,
                slug,
                &canonical,
                Some(version_label.as_str()),
                declared,
                probed_at.clone(),
            )
            .await?;
            debug!(?canonical, installed = true, slug = slug.as_str(), "agent probe hit");
            return Ok(BinaryProbe {
                executable_path: Some(canonical),
                version_label: Some(version_label),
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
            // The help of a CLI says nothing about what the app learned since.
            let all = cached.capabilities() | declared;
            let probed_at = cached.probed_at().map(str::to_owned);
            return Ok(AgentCapabilityProfile::new(all, cached.source(), probed_at));
        }
        let profile =
            CapabilityProber::probe(&executable.to_path_buf(), slug, declared, probed_at.clone())
                .await?;
        if profile.source() == CapabilitySource::Probed {
            services.capability_cache.put(key, profile.clone(), probed_at).await;
        }
        return Ok(profile);
    }
    CapabilityProber::probe(&executable.to_path_buf(), slug, declared, probed_at).await
}
