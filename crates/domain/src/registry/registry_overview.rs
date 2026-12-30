//! [`RegistryOverview`].

use super::cache_usage::CacheUsage;
use super::configured_registry::Registry;
use super::effective_item::EffectiveItem;
use super::registry_lock::RegistryLock;

/// Everything the Registry page shows for one project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryOverview {
    registries: Vec<Registry>,
    skills: Vec<EffectiveItem>,
    rules: Vec<EffectiveItem>,
    hooks: Vec<EffectiveItem>,
    workflows: Vec<EffectiveItem>,
    profiles: Vec<EffectiveItem>,
    cache: CacheUsage,
    lock: RegistryLock,
    lockfile_text: String,
}

impl RegistryOverview {
    /// Creates an overview.
    #[must_use]
    pub fn new(
        registries: Vec<Registry>,
        items: super::effective_set::EffectiveSet,
        cache: CacheUsage,
        lock: RegistryLock,
        lockfile_text: String,
    ) -> Self {
        Self {
            registries,
            skills: items.skills,
            rules: items.rules,
            hooks: items.hooks,
            workflows: items.workflows,
            profiles: items.profiles,
            cache,
            lock,
            lockfile_text,
        }
    }

    /// Configured registries.
    #[must_use]
    pub fn registries(&self) -> &[Registry] {
        &self.registries
    }

    /// Effective skills.
    #[must_use]
    pub fn skills(&self) -> &[EffectiveItem] {
        &self.skills
    }

    /// Effective rules.
    #[must_use]
    pub fn rules(&self) -> &[EffectiveItem] {
        &self.rules
    }

    /// Effective hooks.
    #[must_use]
    pub fn hooks(&self) -> &[EffectiveItem] {
        &self.hooks
    }

    /// Effective workflows.
    #[must_use]
    pub fn workflows(&self) -> &[EffectiveItem] {
        &self.workflows
    }

    /// Effective profiles.
    #[must_use]
    pub fn profiles(&self) -> &[EffectiveItem] {
        &self.profiles
    }

    /// Cache size.
    #[must_use]
    pub const fn cache(&self) -> CacheUsage {
        self.cache
    }

    /// Current lock.
    #[must_use]
    pub const fn lock(&self) -> &RegistryLock {
        &self.lock
    }

    /// Lockfile as written on disk.
    #[must_use]
    pub fn lockfile_text(&self) -> &str {
        &self.lockfile_text
    }
}
