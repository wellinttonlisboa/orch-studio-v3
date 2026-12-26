//! [`UpdateAttentionAndShortcutSettingsOutput`].

use crate::settings::attention_shortcut_settings::AttentionAndShortcutSettings;

/// Saved attention and shortcut settings after an update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateAttentionAndShortcutSettingsOutput {
    /// Values written to persistence.
    pub settings: AttentionAndShortcutSettings,
}
