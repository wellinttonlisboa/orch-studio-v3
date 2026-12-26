//! [`GetUsagePrivacySettingsHandler`].

use crate::settings::ports::UsagePrivacySettingsRepository;
use crate::shared::ports::PortError;
use orch_domain::UsagePrivacySettings;

/// Loads usage privacy settings.
#[derive(Debug, Clone, Default)]
pub struct GetUsagePrivacySettingsQuery;

/// Loaded usage privacy settings.
#[derive(Debug, Clone)]
pub struct GetUsagePrivacySettingsOutput {
    /// `settings` input.
    pub settings: UsagePrivacySettings,
}

/// Loads usage privacy preferences.
pub struct GetUsagePrivacySettingsHandler<'a> {
    repo: &'a dyn UsagePrivacySettingsRepository,
}

impl<'a> GetUsagePrivacySettingsHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn UsagePrivacySettingsRepository) -> Self {
        Self { repo }
    }

    /// Returns persisted settings.
    pub async fn handle(
        &self,
        _query: GetUsagePrivacySettingsQuery,
    ) -> Result<GetUsagePrivacySettingsOutput, PortError> {
        let settings = self.repo.load().await?;
        Ok(GetUsagePrivacySettingsOutput { settings })
    }
}
