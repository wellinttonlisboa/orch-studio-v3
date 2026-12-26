//! [`GetAttentionAndShortcutSettingsOutput`].

use crate::settings::attention_shortcut_settings::AttentionAndShortcutSettings;

/// Loaded attention and shortcut settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetAttentionAndShortcutSettingsOutput {
    /// Current persisted values.
    pub settings: AttentionAndShortcutSettings,
}
