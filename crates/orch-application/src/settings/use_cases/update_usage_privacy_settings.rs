//! [`UpdateUsagePrivacySettingsHandler`].

use crate::settings::ports::UsagePrivacySettingsRepository;
use crate::shared::ports::PortError;
use orch_domain::UsagePrivacySettings;

/// Persists usage privacy settings.
#[derive(Debug, Clone)]
pub struct UpdateUsagePrivacySettingsQuery {
    /// `settings` input.
    pub settings: UsagePrivacySettings,
}

/// Saves usage privacy preferences.
pub struct UpdateUsagePrivacySettingsHandler<'a> {
    repo: &'a dyn UsagePrivacySettingsRepository,
}

impl<'a> UpdateUsagePrivacySettingsHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn UsagePrivacySettingsRepository) -> Self {
        Self { repo }
    }

    /// Persists settings.
    pub async fn handle(&self, query: UpdateUsagePrivacySettingsQuery) -> Result<(), PortError> {
        self.repo.save(&query.settings).await
    }
}
