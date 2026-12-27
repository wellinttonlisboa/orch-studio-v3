//! Loads persisted attention notification and shortcut override settings.

use crate::settings::attention_shortcut_settings::AttentionAndShortcutSettings;
use crate::settings::ports::AttentionShortcutSettingsRepository;
use crate::shared::ports::PortError;

/// Empty query; settings are loaded from persistence.
#[derive(Debug, Clone, Copy, Default)]
pub struct GetAttentionAndShortcutSettingsQuery;

/// Loaded attention and shortcut settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetAttentionAndShortcutSettingsOutput {
    /// Current persisted values.
    pub settings: AttentionAndShortcutSettings,
}

/// Loads persisted attention notification and shortcut settings.
pub struct GetAttentionAndShortcutSettingsHandler<'a> {
    settings: &'a dyn AttentionShortcutSettingsRepository,
}

impl<'a> GetAttentionAndShortcutSettingsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(settings: &'a dyn AttentionShortcutSettingsRepository) -> Self {
        Self { settings }
    }

    /// Returns the current settings snapshot.
    pub async fn handle(
        &self,
        _query: GetAttentionAndShortcutSettingsQuery,
    ) -> Result<GetAttentionAndShortcutSettingsOutput, PortError> {
        let settings = self.settings.load().await?;
        Ok(GetAttentionAndShortcutSettingsOutput { settings })
    }
}
