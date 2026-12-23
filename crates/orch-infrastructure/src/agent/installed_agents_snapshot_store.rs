//! Single-flight installed agents snapshot store.

use std::sync::Arc;

use crate::agent::SearchPathResolver;
use async_trait::async_trait;
use futures::future::join_all;
use orch_application::agent::ports::{AgentRegistry, InstalledAgentsStore};
use orch_application::shared::ports::{Clock, PortError};
use orch_domain::{DetectedAgent, InstalledAgentsSnapshot};
use tokio::sync::{Mutex, RwLock};

/// Cached agent detection with single-flight scanning.
pub struct CachedInstalledAgentsStore {
    registry: Arc<dyn AgentRegistry>,
    search_path: Arc<SearchPathResolver>,
    clock: Arc<dyn Clock>,
    snapshot: RwLock<Option<InstalledAgentsSnapshot>>,
    scan_mutex: Mutex<()>,
}

impl CachedInstalledAgentsStore {
    /// Constructs the store.
    pub fn new(
        registry: Arc<dyn AgentRegistry>,
        search_path: Arc<SearchPathResolver>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            registry,
            search_path,
            clock,
            snapshot: RwLock::new(None),
            scan_mutex: Mutex::new(()),
        }
    }

    async fn scan_all_providers(&self) -> Result<Vec<DetectedAgent>, PortError> {
        let providers: Vec<_> = self.registry.providers().iter().collect();
        let futs = providers.iter().map(|provider| provider.detect());
        let results: Vec<Result<DetectedAgent, PortError>> = join_all(futs).await;
        let mut agents = Vec::with_capacity(results.len());
        for item in results {
            agents.push(item?);
        }
        agents.sort_by_key(|a| a.kind().ordinal());
        Ok(agents)
    }

    async fn read_cached_snapshot(&self) -> Option<InstalledAgentsSnapshot> {
        let guard = self.snapshot.read().await;
        guard.clone()
    }

    async fn ensure_snapshot(&self, force: bool) -> Result<InstalledAgentsSnapshot, PortError> {
        if !force && let Some(cached) = self.read_cached_snapshot().await {
            return Ok(cached);
        }

        let _scan_guard = self.scan_mutex.lock().await;

        if !force && let Some(cached) = self.read_cached_snapshot().await {
            return Ok(cached);
        }

        if force {
            self.search_path.prepare_for_rescan();
        }

        let agents = self.scan_all_providers().await?;
        let snapshot = InstalledAgentsSnapshot::new(self.clock.now_rfc3339(), agents);
        *self.snapshot.write().await = Some(snapshot.clone());
        Ok(snapshot)
    }

    /// Returns the current snapshot without scanning when empty.
    #[must_use]
    pub async fn current_snapshot(&self) -> Option<InstalledAgentsSnapshot> {
        self.snapshot.read().await.clone()
    }

    /// Replaces the cached snapshot (used when background scans detect changes).
    pub async fn replace_snapshot(&self, snapshot: InstalledAgentsSnapshot) {
        *self.snapshot.write().await = Some(snapshot);
    }
}

#[async_trait]
impl InstalledAgentsStore for CachedInstalledAgentsStore {
    async fn list_installed(&self) -> Result<InstalledAgentsSnapshot, PortError> {
        self.ensure_snapshot(false).await
    }

    async fn rescan_installed(&self) -> Result<InstalledAgentsSnapshot, PortError> {
        self.ensure_snapshot(true).await
    }
}

#[cfg(test)]
mod tests {
    use super::CachedInstalledAgentsStore;
    use crate::agent::{
        BuiltinAgentRegistry, CapabilityProbeCache, DetectionServices, SearchPathResolver,
    };
    use crate::system::SystemClock;
    use orch_application::agent::ports::InstalledAgentsStore;
    use orch_application::shared::ports::Clock;
    use std::sync::Arc;
    use tempfile::TempDir;

    struct FixedClock;

    impl Clock for FixedClock {
        fn now_rfc3339(&self) -> String {
            "2020-01-01T00:00:00Z".to_owned()
        }

        fn unix_millis(&self) -> u64 {
            0
        }
    }

    #[tokio::test]
    async fn rescan_returns_populated_snapshot() {
        let dir = TempDir::new().expect("tempdir");
        let clock: Arc<dyn Clock> = Arc::new(FixedClock);
        let services = Arc::new(DetectionServices {
            search_path: Arc::new(SearchPathResolver::new()),
            capability_cache: Arc::new(CapabilityProbeCache::with_config_dir(
                dir.path().to_path_buf(),
            )),
            clock: Arc::new(SystemClock),
        });
        let search_path = Arc::new(SearchPathResolver::new());
        let registry = Arc::new(BuiltinAgentRegistry::new(Arc::clone(&services)));
        let store = CachedInstalledAgentsStore::new(registry, search_path, clock);
        let snapshot = store.rescan_installed().await.expect("rescan");
        assert_ne!(snapshot.detected_at(), "");
        assert!(snapshot.agents().len() > 1);
    }
}
