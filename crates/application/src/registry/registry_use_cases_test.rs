//! Application tests for registry precedence, pinning, and trust.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use domain::{
    CacheUsage, CommitSha, ContentHash, DisplayName, IncomingCommit, ItemKind, ItemOrigin, ItemPin,
    ItemSlug, ItemVersion, Project, ProjectId, ProjectPath, Registry, RegistryId, RegistryItem,
    RegistryLayer, RegistryLock, RegistryRef, RegistryUrl,
};

use super::RegistryWorkspace;
use super::ports::{
    RegistryCache, RegistryCatalog, RegistryItemSource, RegistryLockStore, RegistryMaterializer,
    RegistryOverrideStore, RegistryPinStore,
};
use super::use_cases::{
    GetRegistryOverviewHandler, GetRegistryOverviewQuery, PinRegistryItemHandler,
    PinRegistryItemQuery, TrustRegistryExecutablesHandler, TrustRegistryExecutablesQuery,
};
use crate::project::ports::{ProjectRepository, TrustedCommands};
use crate::shared::ports::{Clock, PortError};

struct FixedClock;

impl Clock for FixedClock {
    fn now_rfc3339(&self) -> String {
        "2026-01-01T00:00:00Z".to_owned()
    }

    fn unix_millis(&self) -> u64 {
        1_700_000_000_000
    }
}

struct MemoryProjects {
    project: Project,
}

#[async_trait]
impl ProjectRepository for MemoryProjects {
    async fn list(&self) -> Result<Vec<Project>, PortError> {
        Ok(vec![self.project.clone()])
    }

    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, PortError> {
        Ok((self.project.id() == id).then(|| self.project.clone()))
    }

    async fn save(&self, _project: &Project) -> Result<(), PortError> {
        Ok(())
    }

    async fn remove(&self, _id: &ProjectId) -> Result<(), PortError> {
        Ok(())
    }
}

struct MemoryCatalog {
    items: Mutex<Vec<Registry>>,
}

#[async_trait]
impl RegistryCatalog for MemoryCatalog {
    async fn list(&self) -> Result<Vec<Registry>, PortError> {
        Ok(self.items.lock().expect("catalog").clone())
    }

    async fn find(&self, id: &RegistryId) -> Result<Option<Registry>, PortError> {
        Ok(self.items.lock().expect("catalog").iter().find(|item| item.id() == id).cloned())
    }

    async fn save(&self, registry: &Registry) -> Result<(), PortError> {
        let mut items = self.items.lock().expect("catalog");
        if let Some(existing) = items.iter_mut().find(|item| item.id() == registry.id()) {
            *existing = registry.clone();
        } else {
            items.push(registry.clone());
        }
        drop(items);
        Ok(())
    }

    async fn remove(&self, id: &RegistryId) -> Result<(), PortError> {
        self.items.lock().expect("catalog").retain(|item| item.id() != id);
        Ok(())
    }
}

struct MemoryCache {
    heads: HashMap<String, CommitSha>,
}

#[async_trait]
impl RegistryCache for MemoryCache {
    async fn fetch(&self, registry: &Registry) -> Result<CommitSha, PortError> {
        self.heads
            .get(registry.id().as_str())
            .cloned()
            .ok_or_else(|| PortError::missing("registry.not_found", registry.id().as_str()))
    }

    async fn checkout(&self, _registry: &Registry, _commit: &CommitSha) -> Result<(), PortError> {
        Ok(())
    }

    async fn clone_dir(&self, registry: &Registry) -> Result<String, PortError> {
        Ok(registry.id().as_str().to_owned())
    }

    async fn incoming_commits(
        &self,
        _registry: &Registry,
        _from: Option<&CommitSha>,
        _to: &CommitSha,
        _layer: RegistryLayer,
    ) -> Result<Vec<IncomingCommit>, PortError> {
        Ok(Vec::new())
    }

    async fn usage(&self) -> Result<CacheUsage, PortError> {
        Ok(CacheUsage::new(self.heads.len() as u32, 1024))
    }
}

struct MemoryItems {
    by_commit: HashMap<String, Vec<RegistryItem>>,
}

#[async_trait]
impl RegistryItemSource for MemoryItems {
    async fn items_at(
        &self,
        _registry: &Registry,
        commit: &CommitSha,
    ) -> Result<Vec<RegistryItem>, PortError> {
        Ok(self.by_commit.get(commit.as_str()).cloned().unwrap_or_default())
    }

    async fn manifest_name(
        &self,
        _registry: &Registry,
        _commit: &CommitSha,
    ) -> Result<Option<String>, PortError> {
        Ok(None)
    }
}

struct MemoryLock {
    lock: Mutex<RegistryLock>,
}

#[async_trait]
impl RegistryLockStore for MemoryLock {
    async fn load(&self, _project_id: &ProjectId) -> Result<RegistryLock, PortError> {
        Ok(self.lock.lock().expect("lock").clone())
    }

    async fn save(&self, _project_id: &ProjectId, lock: &RegistryLock) -> Result<(), PortError> {
        *self.lock.lock().expect("lock") = lock.clone();
        Ok(())
    }

    async fn text(&self, _project_id: &ProjectId) -> Result<String, PortError> {
        Ok(String::new())
    }
}

struct MemoryPins {
    pins: Mutex<Vec<ItemPin>>,
}

#[async_trait]
impl RegistryPinStore for MemoryPins {
    async fn list(&self, _project_id: &ProjectId) -> Result<Vec<ItemPin>, PortError> {
        Ok(self.pins.lock().expect("pins").clone())
    }

    async fn save(&self, _project_id: &ProjectId, pin: &ItemPin) -> Result<(), PortError> {
        let mut pins = self.pins.lock().expect("pins");
        pins.retain(|own| !(own.kind() == pin.kind() && own.slug() == pin.slug()));
        pins.push(pin.clone());
        drop(pins);
        Ok(())
    }

    async fn remove(
        &self,
        _project_id: &ProjectId,
        kind: ItemKind,
        slug: &ItemSlug,
    ) -> Result<(), PortError> {
        self.pins.lock().expect("pins").retain(|own| !(own.kind() == kind && own.slug() == slug));
        Ok(())
    }
}

struct MemoryOverrides {
    items: Mutex<Vec<RegistryItem>>,
}

#[async_trait]
impl RegistryOverrideStore for MemoryOverrides {
    async fn list(&self, _project_id: &ProjectId) -> Result<Vec<RegistryItem>, PortError> {
        Ok(self.items.lock().expect("overrides").clone())
    }

    async fn save(&self, _project_id: &ProjectId, item: &RegistryItem) -> Result<(), PortError> {
        self.items.lock().expect("overrides").push(item.clone());
        Ok(())
    }

    async fn remove(
        &self,
        _project_id: &ProjectId,
        kind: ItemKind,
        slug: &ItemSlug,
    ) -> Result<(), PortError> {
        self.items
            .lock()
            .expect("overrides")
            .retain(|item| !(item.kind() == kind && item.slug() == slug));
        Ok(())
    }
}

struct MemoryMaterializer;

#[async_trait]
impl RegistryMaterializer for MemoryMaterializer {
    async fn materialize(
        &self,
        _project_id: &ProjectId,
        _items: &[domain::EffectiveItem],
    ) -> Result<(), PortError> {
        Ok(())
    }
}

struct MemoryTrusted {
    keys: Mutex<Vec<String>>,
}

#[async_trait]
impl TrustedCommands for MemoryTrusted {
    async fn trust(&self, _project_id: &ProjectId, command: &str) -> Result<(), PortError> {
        self.keys.lock().expect("trust").push(command.to_owned());
        Ok(())
    }

    async fn are_trusted(
        &self,
        _project_id: &ProjectId,
        commands: &[String],
    ) -> Result<Vec<bool>, PortError> {
        let keys = self.keys.lock().expect("trust");
        Ok(commands.iter().map(|command| keys.iter().any(|own| own == command)).collect())
    }
}

fn sha(raw: &str) -> CommitSha {
    CommitSha::new(raw).expect("sha")
}

fn skill(layer: RegistryLayer, slug: &str, version: &str) -> RegistryItem {
    RegistryItem::new(
        ItemKind::Skill,
        ItemSlug::new(slug).expect("slug"),
        ItemVersion::new(version).expect("version"),
        slug,
        "body",
        ItemOrigin::Layer(layer),
    )
}

fn registry(id: &str, layer: RegistryLayer, commit: &str) -> Registry {
    let created = Registry::new(
        RegistryId::new(id).expect("id"),
        id,
        RegistryUrl::new(format!("https://example.test/{id}")).expect("url"),
        RegistryRef::new("main").expect("ref"),
        layer,
    )
    .expect("registry");
    created.synced(sha(commit), 1, false)
}

fn workspace(
    registries: Vec<Registry>,
    lock: RegistryLock,
    items: HashMap<String, Vec<RegistryItem>>,
    heads: HashMap<String, CommitSha>,
) -> (RegistryWorkspace, Arc<MemoryTrusted>, Arc<MemoryPins>) {
    let project = Project::with_default_catalog(
        ProjectId::new("demo").expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new("/tmp/demo").expect("path"),
    )
    .expect("project");
    let trusted = Arc::new(MemoryTrusted { keys: Mutex::new(Vec::new()) });
    let pins = Arc::new(MemoryPins { pins: Mutex::new(Vec::new()) });
    let workspace = RegistryWorkspace {
        catalog: Arc::new(MemoryCatalog { items: Mutex::new(registries) }),
        cache: Arc::new(MemoryCache { heads }),
        items: Arc::new(MemoryItems { by_commit: items }),
        lock: Arc::new(MemoryLock { lock: Mutex::new(lock) }),
        pins: pins.clone(),
        overrides: Arc::new(MemoryOverrides { items: Mutex::new(Vec::new()) }),
        materializer: Arc::new(MemoryMaterializer),
        projects: Arc::new(MemoryProjects { project }),
        trusted: trusted.clone(),
        clock: Arc::new(FixedClock),
    };
    (workspace, trusted, pins)
}

fn lock_of(layer: RegistryLayer, url: &str, commit: &str) -> domain::LockEntry {
    domain::LockEntry::new(
        layer,
        RegistryUrl::new(url).expect("url"),
        RegistryRef::new("main").expect("ref"),
        sha(commit),
    )
}

#[tokio::test]
async fn workspace_overrides_organization_for_the_same_slug() {
    let org = registry("org-reg", RegistryLayer::Organization, "aaaaaaa");
    let workspace_reg = registry("ws-reg", RegistryLayer::Workspace, "bbbbbbb");
    let lock = RegistryLock::new(vec![
        lock_of(RegistryLayer::Organization, org.url().as_str(), "aaaaaaa"),
        lock_of(RegistryLayer::Workspace, workspace_reg.url().as_str(), "bbbbbbb"),
    ]);
    let mut items = HashMap::new();
    items.insert(
        "aaaaaaa".to_owned(),
        vec![skill(RegistryLayer::Organization, "api-contract-first", "2.0.0")],
    );
    items.insert(
        "bbbbbbb".to_owned(),
        vec![skill(RegistryLayer::Workspace, "api-contract-first", "2.1.0")],
    );
    let mut heads = HashMap::new();
    heads.insert("org-reg".to_owned(), sha("aaaaaaa"));
    heads.insert("ws-reg".to_owned(), sha("bbbbbbb"));
    let (workspace, _, _) = workspace(vec![org, workspace_reg], lock, items, heads);
    let overview = GetRegistryOverviewHandler::new(&workspace)
        .handle(GetRegistryOverviewQuery { project_id: "demo".to_owned() })
        .await
        .expect("overview");
    let item = overview.skills().first().expect("skill");
    assert_eq!(item.item().origin(), ItemOrigin::Layer(RegistryLayer::Workspace));
    assert_eq!(item.item().version().as_str(), "2.1.0");
    assert_eq!(item.resolution().kind(), "overrides");
}

#[tokio::test]
async fn pinning_keeps_the_current_version() {
    let org = registry("org-reg", RegistryLayer::Organization, "aaaaaaa");
    let lock = RegistryLock::new(vec![lock_of(
        RegistryLayer::Organization,
        org.url().as_str(),
        "aaaaaaa",
    )]);
    let mut items = HashMap::new();
    items.insert(
        "aaaaaaa".to_owned(),
        vec![skill(RegistryLayer::Organization, "pr-review", "1.4.2")],
    );
    let mut heads = HashMap::new();
    heads.insert("org-reg".to_owned(), sha("aaaaaaa"));
    let (workspace, _, pins) = workspace(vec![org], lock, items, heads);
    PinRegistryItemHandler::new(&workspace)
        .handle(PinRegistryItemQuery {
            project_id: "demo".to_owned(),
            kind: "skill".to_owned(),
            slug: "pr-review".to_owned(),
        })
        .await
        .expect("pin");
    assert_eq!(pins.pins.lock().expect("pins").len(), 1);
    let overview = GetRegistryOverviewHandler::new(&workspace)
        .handle(GetRegistryOverviewQuery { project_id: "demo".to_owned() })
        .await
        .expect("overview");
    assert!(overview.skills().first().expect("skill").is_pinned());
}

#[tokio::test]
async fn trusting_a_hash_records_the_registry_exec_key() {
    let org = registry("org-reg", RegistryLayer::Organization, "aaaaaaa");
    let lock = RegistryLock::empty();
    let (workspace, trusted, _) = workspace(vec![org], lock, HashMap::new(), HashMap::new());
    let hash = "a".repeat(64);
    TrustRegistryExecutablesHandler::new(&workspace)
        .handle(TrustRegistryExecutablesQuery {
            project_id: "demo".to_owned(),
            hashes: vec![hash.clone()],
        })
        .await
        .expect("trust");
    let key = ContentHash::new(hash).expect("hash").trust_key();
    assert_eq!(trusted.keys.lock().expect("trust").as_slice(), &[key]);
}
