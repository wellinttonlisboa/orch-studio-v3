//! [`UpdateSettingsHandler`].

use orch_domain::{AppSettings, DeveloperProfile, LanguagePreference, ThemePreference};

use super::output::UpdateSettingsOutput;
use super::query::UpdateSettingsQuery;
use crate::settings::ports::AppSettingsRepository;
use crate::shared::ports::PortError;

/// Persists machine-wide app settings.
pub struct UpdateSettingsHandler<'a> {
    repo: &'a dyn AppSettingsRepository,
}

impl<'a> UpdateSettingsHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn AppSettingsRepository) -> Self {
        Self { repo }
    }

    /// Validates, saves, and returns settings.
    pub async fn handle(
        &self,
        query: UpdateSettingsQuery,
    ) -> Result<UpdateSettingsOutput, PortError> {
        let theme = ThemePreference::from_str_token(&query.theme)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let language = LanguagePreference::from_str_token(&query.language)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let developer_profile = DeveloperProfile::new(
            query.developer_name,
            query.developer_email,
            query.developer_handle,
        )
        .map_err(|e| PortError::Validation(e.to_string()))?;
        let settings = AppSettings::restore(theme, language, developer_profile);
        self.repo.save(&settings).await?;
        Ok(UpdateSettingsOutput { settings })
    }
}
