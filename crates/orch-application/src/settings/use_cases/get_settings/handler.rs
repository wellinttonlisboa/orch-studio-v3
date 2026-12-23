//! [`GetSettingsHandler`].

use super::output::GetSettingsOutput;
use super::query::GetSettingsQuery;
use crate::settings::ports::AppSettingsRepository;
use crate::shared::ports::PortError;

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
