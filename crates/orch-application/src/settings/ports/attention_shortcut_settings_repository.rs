//! [`AttentionShortcutSettingsRepository`].

#![allow(missing_docs)]

use async_trait::async_trait;

use crate::settings::attention_shortcut_settings::AttentionAndShortcutSettings;
use crate::shared::ports::PortError;

/// Persists attention notification + shortcut override preferences.
#[async_trait]
pub trait AttentionShortcutSettingsRepository: Send + Sync {
    /// Loads settings or defaults when missing.
    async fn load(&self) -> Result<AttentionAndShortcutSettings, PortError>;

    /// Persists settings.
    async fn save(&self, settings: &AttentionAndShortcutSettings) -> Result<(), PortError>;
}
