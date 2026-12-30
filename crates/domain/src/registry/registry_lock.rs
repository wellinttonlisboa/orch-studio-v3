//! [`RegistryLock`].

use super::lock_entry::LockEntry;
use super::registry_layer::RegistryLayer;

/// Pins of every git registry of a project.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RegistryLock {
    entries: Vec<LockEntry>,
}

impl RegistryLock {
    /// Empty lockfile.
    #[must_use]
    pub const fn empty() -> Self {
        Self { entries: Vec::new() }
    }

    /// Creates a lock from entries, keeping one per layer.
    #[must_use]
    pub fn new(entries: Vec<LockEntry>) -> Self {
        let mut kept: Vec<LockEntry> = Vec::new();
        for entry in entries {
            if let Some(existing) = kept.iter_mut().find(|own| own.layer() == entry.layer()) {
                *existing = entry;
            } else {
                kept.push(entry);
            }
        }
        kept.sort_by_key(|entry| entry.layer().rank());
        Self { entries: kept }
    }

    /// Entries, Organization first.
    #[must_use]
    pub fn entries(&self) -> &[LockEntry] {
        &self.entries
    }

    /// Entry of a layer.
    #[must_use]
    pub fn of_layer(&self, layer: RegistryLayer) -> Option<&LockEntry> {
        self.entries.iter().find(|entry| entry.layer() == layer)
    }

    /// Replaces or inserts the entry of a layer.
    #[must_use]
    pub fn with_entry(self, entry: LockEntry) -> Self {
        let mut entries = self.entries;
        entries.retain(|own| own.layer() != entry.layer());
        entries.push(entry);
        Self::new(entries)
    }

    /// Drops the entry of a layer.
    #[must_use]
    pub fn without_layer(self, layer: RegistryLayer) -> Self {
        Self { entries: self.entries.into_iter().filter(|entry| entry.layer() != layer).collect() }
    }
}
