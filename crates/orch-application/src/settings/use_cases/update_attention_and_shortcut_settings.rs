//! Updates attention notification and shortcut override settings.

use crate::settings::attention_shortcut_settings::AttentionAndShortcutSettings;
use crate::settings::ports::AttentionShortcutSettingsRepository;
use crate::shared::ports::PortError;
use orch_domain::{AttentionPreferences, ShortcutOverrides};
use std::collections::BTreeMap;

/// Incoming settings update from the driving adapter.
#[derive(Debug, Clone)]
pub struct UpdateAttentionAndShortcutSettingsQuery {
    /// Whether to surface needs-you attention items.
    pub notify_on_needs_you: bool,
    /// Whether to surface verification gate failures.
    pub notify_on_gate_failure: bool,
    /// Whether to surface automation failures.
    pub notify_on_automation_failure: bool,
    /// Projects excluded from attention notifications.
    pub muted_project_ids: Vec<String>,
    /// Chord overrides keyed by shortcut id.
    pub shortcut_bindings: BTreeMap<String, String>,
}

/// Saved attention and shortcut settings after an update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateAttentionAndShortcutSettingsOutput {
    /// Values written to persistence.
    pub settings: AttentionAndShortcutSettings,
}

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
