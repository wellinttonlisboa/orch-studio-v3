//! In-memory and on-disk cache for probed capabilities.

use orch_domain::{AgentCapabilities, AgentCapabilityProfile, CapabilitySource};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use tokio::sync::RwLock;

use super::capability_prober::CapabilityProbeKey;

const CACHE_FILE: &str = "agent-capability-probe-cache.json";

/// Persisted cache entry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct CachedProbeEntry {
    key: CapabilityProbeKey,
    capabilities_bits: u32,
    version_label: Option<String>,
    probed_at: Option<String>,
}

/// Capability probe cache.
pub struct CapabilityProbeCache {
    path: PathBuf,
    memory: RwLock<HashMap<CapabilityProbeKey, AgentCapabilityProfile>>,
}

impl CapabilityProbeCache {
    /// Opens cache under the Orch config directory.
    #[must_use]
    pub fn with_config_dir(config_dir: PathBuf) -> Self {
        Self { path: config_dir.join(CACHE_FILE), memory: RwLock::new(HashMap::new()) }
    }

    /// Loads disk entries into memory (best effort).
    pub async fn warm_from_disk(&self) {
        let Ok(bytes) = tokio::fs::read(&self.path).await else {
            return;
        };
        let Ok(entries) = serde_json::from_slice::<Vec<CachedProbeEntry>>(&bytes) else {
            return;
        };
        let mut guard = self.memory.write().await;
        for entry in entries {
            let caps = AgentCapabilities::from_bits_truncate(entry.capabilities_bits);
            guard.insert(
                entry.key,
                AgentCapabilityProfile::new(caps, CapabilitySource::Probed, entry.probed_at),
            );
        }
    }

    /// Returns a cached profile when the key still matches.
    pub async fn get(&self, key: &CapabilityProbeKey) -> Option<AgentCapabilityProfile> {
        self.memory
            .read()
            .await
            .get(key)
            .cloned()
            .filter(|profile| profile.source() == CapabilitySource::Probed)
    }

    /// Stores a probed profile and persists the cache file.
    pub async fn put(
        &self,
        key: CapabilityProbeKey,
        profile: AgentCapabilityProfile,
        probed_at: String,
    ) {
        if profile.source() != CapabilitySource::Probed {
            return;
        }
        let stored = AgentCapabilityProfile::new(
            profile.capabilities(),
            CapabilitySource::Probed,
            Some(probed_at),
        );
        self.memory.write().await.insert(key, stored);
        self.persist().await;
    }

    async fn persist(&self) {
        let guard = self.memory.read().await;
        let entries: Vec<CachedProbeEntry> = guard
            .iter()
            .map(|(key, profile)| CachedProbeEntry {
                key: key.clone(),
                capabilities_bits: profile.capabilities().bits(),
                version_label: key.version_label.clone(),
                probed_at: profile.probed_at().map(str::to_owned),
            })
            .collect();
        drop(guard);
        if let Ok(json) = serde_json::to_vec_pretty(&entries) {
            let _ = tokio::fs::write(&self.path, json).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CapabilityProbeCache;
    use crate::agent::capability_prober::CapabilityProbeKey;
    use orch_domain::{AgentCapabilities, AgentCapabilityProfile, CapabilitySource};
    use std::io::Write;
    use tempfile::TempDir;

    #[tokio::test]
    async fn fallback_profile_is_not_stored() {
        let dir = TempDir::new().expect("tempdir");
        let cache = CapabilityProbeCache::with_config_dir(dir.path().to_path_buf());
        let key = CapabilityProbeKey {
            canonical_path: "/bin/x".to_owned(),
            mtime_unix: 1,
            size_bytes: 1,
            version_label: None,
        };
        cache
            .put(
                key.clone(),
                AgentCapabilityProfile::declared_fallback(AgentCapabilities::HEADLESS),
                "2020-01-01T00:00:00Z".to_owned(),
            )
            .await;
        assert!(cache.get(&key).await.is_none());
    }

    #[tokio::test]
    async fn probed_at_survives_save_and_reload() {
        let dir = TempDir::new().expect("tempdir");
        let cache = CapabilityProbeCache::with_config_dir(dir.path().to_path_buf());
        let key = CapabilityProbeKey {
            canonical_path: "/bin/probe".to_owned(),
            mtime_unix: 42,
            size_bytes: 7,
            version_label: Some("9".to_owned()),
        };
        let probed_at = "2030-06-01T12:00:00Z".to_owned();
        let profile = AgentCapabilityProfile::new(
            AgentCapabilities::MCP | AgentCapabilities::RULE_SYNC,
            CapabilitySource::Probed,
            Some(probed_at.clone()),
        );
        cache.put(key.clone(), profile, probed_at.clone()).await;

        let reloaded = CapabilityProbeCache::with_config_dir(dir.path().to_path_buf());
        reloaded.warm_from_disk().await;
        let stored = reloaded.get(&key).await.expect("cached profile");
        assert_eq!(stored.probed_at().as_deref(), Some(probed_at.as_str()));
    }

    #[tokio::test]
    async fn cache_misses_when_mtime_changes() {
        let dir = TempDir::new().expect("tempdir");
        let path = dir.path().join("bin");
        std::fs::write(&path, "v1").expect("write");
        let cache = CapabilityProbeCache::with_config_dir(dir.path().to_path_buf());
        let key = CapabilityProbeKey::from_binary(&path, Some("1")).expect("key");
        let profile =
            AgentCapabilityProfile::new(AgentCapabilities::MCP, CapabilitySource::Probed, None);
        cache.put(key.clone(), profile, "2020-01-01T00:00:00Z".to_owned()).await;
        assert!(cache.get(&key).await.is_some());
        std::thread::sleep(std::time::Duration::from_secs(1));
        let mut file = std::fs::OpenOptions::new().append(true).open(&path).expect("open");
        writeln!(file, "v2").expect("touch");
        let new_key = CapabilityProbeKey::from_binary(&path, Some("1")).expect("key2");
        assert!(cache.get(&new_key).await.is_none());
    }
}
