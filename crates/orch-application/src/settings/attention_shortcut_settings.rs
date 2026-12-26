//! [`AttentionAndShortcutSettings`] read model.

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

    /// Notification routing and mute-list preferences.
    #[must_use]
    pub fn attention(&self) -> &AttentionPreferences {
        &self.attention
    }

    /// User overrides for global keyboard chords.
    #[must_use]
    pub fn shortcuts(&self) -> &ShortcutOverrides {
        &self.shortcuts
    }
}
