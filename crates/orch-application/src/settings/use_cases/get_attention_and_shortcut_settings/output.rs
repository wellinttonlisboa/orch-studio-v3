//! [`GetAttentionAndShortcutSettingsOutput`].

use crate::settings::attention_shortcut_settings::AttentionAndShortcutSettings;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetAttentionAndShortcutSettingsOutput {
    pub settings: AttentionAndShortcutSettings,
}
