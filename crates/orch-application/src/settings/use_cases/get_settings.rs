//! Get app settings use case.

use crate::settings::ports::AppSettingsRepository;
use crate::shared::ports::PortError;
use orch_domain::AppSettings;

/// Loads persisted app settings (defaults when missing).
pub struct GetSettingsQuery;

/// Loaded app settings.
pub struct GetSettingsOutput {
    /// Settings aggregate.
    pub settings: AppSettings,
}

/// Loads machine-wide app settings.
pub struct GetSettingsHandler<'a> {
    repo: &'a dyn AppSettingsRepository,
}

impl<'a> GetSettingsHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn AppSettingsRepository) -> Self {
        Self { repo }
    }

    /// Returns persisted settings.
    pub async fn handle(&self, _query: GetSettingsQuery) -> Result<GetSettingsOutput, PortError> {
        let settings = self.repo.load().await?;
        Ok(GetSettingsOutput { settings })
    }
}
