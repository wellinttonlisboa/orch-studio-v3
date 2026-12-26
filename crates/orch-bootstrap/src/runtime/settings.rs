//! Settings of this machine.

use super::OrchRuntime;
use super::foundation::Foundation;
use orch_application::settings::ports::{
    AppSettingsRepository, AttentionShortcutSettingsRepository, UsagePrivacySettingsRepository,
};
use orch_infrastructure::settings::{
    FileAppSettingsRepository, FileAttentionShortcutSettingsRepository,
    FileUsagePrivacySettingsRepository,
};
use std::sync::Arc;

/// Settings of this machine.
pub(super) struct SettingsPorts {
    pub(super) app: Arc<dyn AppSettingsRepository>,
    pub(super) usage_privacy: Arc<dyn UsagePrivacySettingsRepository>,
    pub(super) attention_shortcut: Arc<dyn AttentionShortcutSettingsRepository>,
}

impl SettingsPorts {
    pub(super) fn wire(base: &Foundation) -> Self {
        let app: Arc<dyn AppSettingsRepository> =
            Arc::new(FileAppSettingsRepository::new(base.config_dir.clone()));
        let usage_privacy: Arc<dyn UsagePrivacySettingsRepository> =
            Arc::new(FileUsagePrivacySettingsRepository::new(base.config_dir.clone()));
        let attention_shortcut: Arc<dyn AttentionShortcutSettingsRepository> =
            Arc::new(FileAttentionShortcutSettingsRepository::new(base.config_dir.clone()));
        Self { app, usage_privacy, attention_shortcut }
    }
}

impl OrchRuntime {
    /// Usage privacy settings repository.
    #[must_use]
    pub fn usage_privacy_settings(&self) -> &dyn UsagePrivacySettingsRepository {
        self.settings.usage_privacy.as_ref()
    }

    /// App settings repository.
    #[must_use]
    pub fn app_settings(&self) -> &dyn AppSettingsRepository {
        self.settings.app.as_ref()
    }

    /// Attention notification and keyboard shortcut preferences.
    #[must_use]
    pub fn attention_shortcut_settings(&self) -> &dyn AttentionShortcutSettingsRepository {
        self.settings.attention_shortcut.as_ref()
    }
}
