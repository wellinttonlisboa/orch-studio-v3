//! Update app settings use case.

use crate::settings::ports::AppSettingsRepository;
use crate::shared::ports::PortError;
use orch_domain::{AppSettings, DeveloperProfile, LanguagePreference, ThemePreference};

/// Full settings replacement payload (parsed in the handler).
pub struct UpdateSettingsQuery {
    /// Theme token (`system`, `dark`, `light`).
    pub theme: String,
    /// Language token (`en`, `pt-BR`, `es`).
    pub language: String,
    /// Optional display name.
    pub developer_name: Option<String>,
    /// Optional email.
    pub developer_email: Option<String>,
    /// Optional handle.
    pub developer_handle: Option<String>,
}

/// Saved settings.
pub struct UpdateSettingsOutput {
    /// Persisted settings aggregate.
    pub settings: AppSettings,
}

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
