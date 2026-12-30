//! Ports of the registry context, held together for the use cases.

use std::sync::Arc;

use domain::{
    CacheUsage, EffectiveItem, ItemKind, ProjectId, Registry, RegistryItem, RegistryLock,
    RegistryOverview, resolve_effective,
};

use super::ports::{
    RegistryCache, RegistryCatalog, RegistryItemSource, RegistryLockStore, RegistryMaterializer,
    RegistryOverrideStore, RegistryPinStore,
};
use crate::project::ports::{ProjectRepository, TrustedCommands};
use crate::shared::ports::{Clock, PortError};

/// Everything a registry use case needs from outside.
#[derive(Clone)]
pub struct RegistryWorkspace {
    /// Configured registries.
    pub catalog: Arc<dyn RegistryCatalog>,
    /// Local clones.
    pub cache: Arc<dyn RegistryCache>,
    /// Items of a clone.
    pub items: Arc<dyn RegistryItemSource>,
    /// Lockfile.
    pub lock: Arc<dyn RegistryLockStore>,
    /// Pins.
    pub pins: Arc<dyn RegistryPinStore>,
    /// Project overrides.
    pub overrides: Arc<dyn RegistryOverrideStore>,
    /// Materialize into the project.
    pub materializer: Arc<dyn RegistryMaterializer>,
    /// Projects.
    pub projects: Arc<dyn ProjectRepository>,
    /// Trusted executable hashes.
    pub trusted: Arc<dyn TrustedCommands>,
    /// Clock.
    pub clock: Arc<dyn Clock>,
}

impl RegistryWorkspace {
    /// Loads a project or answers that it is missing.
    pub async fn require_project(&self, project_id: &str) -> Result<ProjectId, PortError> {
        let id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        if self.projects.find_by_id(&id).await?.is_none() {
            return Err(PortError::missing("project.not_found", project_id));
        }
        Ok(id)
    }

    /// Reads items of every locked registry, plus project overrides.
    pub async fn layered_items(
        &self,
        project_id: &ProjectId,
    ) -> Result<(Vec<RegistryItem>, Vec<RegistryItem>, RegistryLock), PortError> {
        let lock = self.lock.load(project_id).await?;
        let registries = self.catalog.list().await?;
        let mut layered = Vec::new();
        for registry in &registries {
            let Some(entry) = lock.of_layer(registry.layer()) else {
                continue;
            };
            let mut items = self.items.items_at(registry, entry.commit()).await?;
            layered.append(&mut items);
        }
        let overrides = self.overrides.list(project_id).await?;
        Ok((layered, overrides, lock))
    }

    /// Effective items of every kind.
    pub async fn effective(
        &self,
        project_id: &ProjectId,
    ) -> Result<[Vec<EffectiveItem>; 5], PortError> {
        let (layered, overrides, _) = self.layered_items(project_id).await?;
        let pins = self.pins.list(project_id).await?;
        Ok(ItemKind::all().map(|kind| resolve_effective(kind, &layered, &overrides, &pins)))
    }

    /// Builds the overview of the Registry page.
    pub async fn overview(&self, project_id: &ProjectId) -> Result<RegistryOverview, PortError> {
        let mut registries = self.catalog.list().await?;
        registries.sort_by_key(|registry| registry.layer().rank());
        let [skills, rules, hooks, workflows, profiles] = self.effective(project_id).await?;
        let cache = self.cache.usage().await.unwrap_or(CacheUsage::new(0, 0));
        let lock = self.lock.load(project_id).await?;
        let lockfile_text = self.lock.text(project_id).await.unwrap_or_default();
        Ok(RegistryOverview::new(
            registries,
            domain::EffectiveSet { skills, rules, hooks, workflows, profiles },
            cache,
            lock,
            lockfile_text,
        ))
    }

    /// Finds a registry by id.
    pub async fn require_registry(&self, id: &str) -> Result<Registry, PortError> {
        let id = domain::RegistryId::new(id).map_err(PortError::rejected)?;
        self.catalog
            .find(&id)
            .await?
            .ok_or_else(|| PortError::missing("registry.not_found", id.as_str()))
    }
}
