//! [`AttentionAndShortcutSettings`] read model.

#![allow(missing_docs)]

use orch_domain::{AttentionPreferences, ShortcutOverrides};

/// Combined attention + shortcut preferences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttentionAndShortcutSettings {
    attention: AttentionPreferences,
    shortcuts: ShortcutOverrides,
}

impl AttentionAndShortcutSettings {
    /// Builds validated settings.
    #[must_use]
    pub fn new(attention: AttentionPreferences, shortcuts: ShortcutOverrides) -> Self {
        Self { attention, shortcuts }
    }

    /// Defaults for a fresh install.
    #[must_use]
    pub fn default_values() -> Self {
        Self {
            attention: AttentionPreferences::default_values(),
            shortcuts: ShortcutOverrides::empty(),
        }
    }

    #[must_use]
    pub fn attention(&self) -> &AttentionPreferences {
        &self.attention
    }

    #[must_use]
    pub fn shortcuts(&self) -> &ShortcutOverrides {
        &self.shortcuts
    }
}
