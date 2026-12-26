//! [`UpdateAttentionAndShortcutSettingsHandler`].

use orch_domain::{AttentionPreferences, ShortcutOverrides};

use super::output::UpdateAttentionAndShortcutSettingsOutput;
use super::query::UpdateAttentionAndShortcutSettingsQuery;
use crate::settings::attention_shortcut_settings::AttentionAndShortcutSettings;
use crate::settings::ports::AttentionShortcutSettingsRepository;
use crate::shared::ports::PortError;

/// Persists attention notification and shortcut override settings.
pub struct UpdateAttentionAndShortcutSettingsHandler<'a> {
    settings: &'a dyn AttentionShortcutSettingsRepository,
}

impl<'a> UpdateAttentionAndShortcutSettingsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(settings: &'a dyn AttentionShortcutSettingsRepository) -> Self {
        Self { settings }
    }

    /// Validates input and saves settings.
    pub async fn handle(
        &self,
        query: UpdateAttentionAndShortcutSettingsQuery,
    ) -> Result<UpdateAttentionAndShortcutSettingsOutput, PortError> {
        let attention = AttentionPreferences::restore(
            query.notify_on_needs_you,
            query.notify_on_gate_failure,
            query.notify_on_automation_failure,
            query.muted_project_ids,
        )
        .map_err(|e| PortError::Validation(e.to_string()))?;
        let shortcuts = ShortcutOverrides::restore(query.shortcut_bindings)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let bundle = AttentionAndShortcutSettings::new(attention, shortcuts);
        self.settings.save(&bundle).await?;
        Ok(UpdateAttentionAndShortcutSettingsOutput { settings: bundle })
    }
}
