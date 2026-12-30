//! Add a git registry.

use domain::{
    LockEntry, Registry, RegistryId, RegistryLayer, RegistryRef, RegistryStatus, RegistryUrl,
};

use crate::registry::registry_workspace::RegistryWorkspace;
use crate::shared::ports::PortError;

/// Adds a registry.
pub struct AddRegistryQuery {
    /// Display name. Empty uses the URL.
    pub name: String,
    /// Git URL.
    pub url: String,
    /// Tag or branch.
    pub git_ref: String,
    /// Layer id: organization, user, or workspace. `org` is accepted.
    pub layer: String,
    /// Project that receives the lockfile pin. Empty skips the lockfile.
    pub project_id: String,
}

/// Adds a registry, clones it, and pins the current commit of the ref.
pub struct AddRegistryHandler<'a> {
    workspace: &'a RegistryWorkspace,
}

impl<'a> AddRegistryHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(workspace: &'a RegistryWorkspace) -> Self {
        Self { workspace }
    }

    /// Adds the registry.
    pub async fn handle(&self, query: AddRegistryQuery) -> Result<Registry, PortError> {
        let layer = RegistryLayer::parse(&query.layer).map_err(PortError::rejected)?;
        let url = RegistryUrl::new(query.url).map_err(PortError::rejected)?;
        let git_ref = RegistryRef::new(query.git_ref).map_err(PortError::rejected)?;
        let existing = self.workspace.catalog.list().await?;
        if existing.iter().any(|registry| registry.layer() == layer) {
            return Err(PortError::invalid("registry.layer_taken", layer.lock_id()));
        }
        let id = RegistryId::from_layer_and_url(layer.lock_id(), url.as_str())
            .map_err(PortError::rejected)?;
        let name = if query.name.trim().is_empty() { url.display_host() } else { query.name };
        let registry = Registry::new(id, name, url, git_ref, layer).map_err(PortError::rejected)?;
        let commit = self.workspace.cache.fetch(&registry).await?;
        self.workspace.cache.checkout(&registry, &commit).await?;
        let named = match self.workspace.items.manifest_name(&registry, &commit).await? {
            Some(manifest) if registry.name() == registry.url().display_host() => Registry::new(
                registry.id().clone(),
                manifest,
                registry.url().clone(),
                registry.git_ref().clone(),
                registry.layer(),
            )
            .map_err(PortError::rejected)?,
            _ => registry,
        };
        let now = self.workspace.clock.unix_millis();
        let saved = named.synced(commit.clone(), now, false);
        self.workspace.catalog.save(&saved).await?;
        if !query.project_id.is_empty() {
            let project_id = self.workspace.require_project(&query.project_id).await?;
            let lock = self.workspace.lock.load(&project_id).await?;
            let entry =
                LockEntry::new(saved.layer(), saved.url().clone(), saved.git_ref().clone(), commit);
            self.workspace.lock.save(&project_id, &lock.with_entry(entry)).await?;
        }
        let _ = RegistryStatus::UpToDate;
        Ok(saved)
    }
}
