//! [`UpdateUsagePrivacySettingsHandler`].

use crate::settings::ports::UsagePrivacySettingsRepository;
use crate::shared::ports::PortError;
use domain::UsagePrivacySettings;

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

    /// Persists settings. The answer about the history of the CLIs stays: it is given elsewhere.
    pub async fn handle(
        &self,
        query: UpdateUsagePrivacySettingsQuery,
    ) -> Result<UsagePrivacySettings, PortError> {
        let answer = self.repo.load().await?.cli_history();
        let settings = query.settings.with_cli_history(answer);
        self.repo.save(&settings).await?;
        Ok(settings)
    }
}
