//! Settings of this machine.

use super::Runtime;
use super::foundation::Foundation;
use application::settings::ports::{
    AppSettingsRepository, AttentionShortcutSettingsRepository, ConversationDefaultsRepository,
    UsagePrivacySettingsRepository,
};
use application::settings::use_cases::ProjectOverridesPorts;
use infrastructure::settings::{
    FileAppSettingsRepository, FileAttentionShortcutSettingsRepository,
    FileConversationDefaultsRepository, FileUsagePrivacySettingsRepository,
};
use std::sync::Arc;

/// Settings of this machine.
pub(super) struct SettingsPorts {
    pub(super) app: Arc<dyn AppSettingsRepository>,
    pub(super) usage_privacy: Arc<dyn UsagePrivacySettingsRepository>,
    pub(super) attention_shortcut: Arc<dyn AttentionShortcutSettingsRepository>,
    pub(super) conversation_defaults: Arc<dyn ConversationDefaultsRepository>,
}

impl SettingsPorts {
    pub(super) fn wire(base: &Foundation) -> Self {
        let app: Arc<dyn AppSettingsRepository> =
            Arc::new(FileAppSettingsRepository::new(base.config_dir.clone()));
        let usage_privacy: Arc<dyn UsagePrivacySettingsRepository> =
            Arc::new(FileUsagePrivacySettingsRepository::new(base.config_dir.clone()));
        let attention_shortcut: Arc<dyn AttentionShortcutSettingsRepository> =
            Arc::new(FileAttentionShortcutSettingsRepository::new(base.config_dir.clone()));
        let conversation_defaults: Arc<dyn ConversationDefaultsRepository> =
            Arc::new(FileConversationDefaultsRepository::new(&base.config_dir));
        Self { app, usage_privacy, attention_shortcut, conversation_defaults }
    }
}

impl Runtime {
    /// How conversations begin.
    #[must_use]
    pub fn conversation_defaults(&self) -> &dyn ConversationDefaultsRepository {
        self.settings.conversation_defaults.as_ref()
    }

    /// Where the choices of the projects are.
    #[must_use]
    pub fn project_overrides(&self) -> ProjectOverridesPorts<'_> {
        ProjectOverridesPorts {
            projects: self.projects(),
            conversations: self.conversation_defaults(),
            stage_agents: self.agents.stage_agents.as_ref(),
            git: self.git_choices(),
            attention: self.attention_shortcut_settings(),
            hooks: self.stage_hooks(),
            gates: self.verification_gates(),
            actions: self.project_actions(),
            memory: self.memory_choices(),
        }
    }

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
