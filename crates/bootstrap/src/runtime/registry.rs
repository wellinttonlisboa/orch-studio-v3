//! Central registry ports.

use std::sync::Arc;

use application::registry::RegistryWorkspace;
use application::registry::ports::{
    RegistryCache, RegistryCatalog, RegistryItemSource, RegistryLockStore, RegistryMaterializer,
    RegistryOverrideStore, RegistryPinStore,
};
use infrastructure::registry::{
    FileRegistryCatalog, FileRegistryLockStore, FileRegistryOverrideStore, FileRegistryPinStore,
    FsRegistryItemSource, FsRegistryMaterializer, GitRegistryCache,
};

use super::Runtime;
use super::foundation::Foundation;
use super::project::ProjectPorts;

/// Registry adapters.
pub(super) struct RegistryPorts {
    pub(super) workspace: RegistryWorkspace,
}

impl RegistryPorts {
    pub(super) fn wire(base: &Foundation, project: &ProjectPorts) -> Self {
        let catalog: Arc<dyn RegistryCatalog> =
            Arc::new(FileRegistryCatalog::new(&base.config_dir));
        let cache: Arc<dyn RegistryCache> = Arc::new(GitRegistryCache::new(&base.config_dir));
        let items: Arc<dyn RegistryItemSource> =
            Arc::new(FsRegistryItemSource::new(Arc::clone(&cache)));
        let lock: Arc<dyn RegistryLockStore> =
            Arc::new(FileRegistryLockStore::new(Arc::clone(&project.projects)));
        let pins: Arc<dyn RegistryPinStore> =
            Arc::new(FileRegistryPinStore::new(Arc::clone(&project.projects)));
        let overrides: Arc<dyn RegistryOverrideStore> =
            Arc::new(FileRegistryOverrideStore::new(Arc::clone(&project.projects)));
        let materializer: Arc<dyn RegistryMaterializer> = Arc::new(FsRegistryMaterializer::new(
            Arc::clone(&project.projects),
            Arc::clone(&project.trusted_commands),
        ));
        Self {
            workspace: RegistryWorkspace {
                catalog,
                cache,
                items,
                lock,
                pins,
                overrides,
                materializer,
                projects: Arc::clone(&project.projects),
                trusted: Arc::clone(&project.trusted_commands),
                clock: Arc::clone(&base.clock),
            },
        }
    }
}

impl Runtime {
    /// Registry workspace of ports.
    #[must_use]
    pub fn registry(&self) -> &RegistryWorkspace {
        &self.registry.workspace
    }
}
