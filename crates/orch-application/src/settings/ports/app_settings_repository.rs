//! Outbound port for machine-wide [`AppSettings`].

use async_trait::async_trait;
use orch_domain::AppSettings;

use crate::shared::ports::PortError;

/// Persists app settings under the user config directory.
#[async_trait]
pub trait AppSettingsRepository: Send + Sync {
    /// Loads settings or returns defaults when missing.
    async fn load(&self) -> Result<AppSettings, PortError>;

    /// Persists settings atomically.
    async fn save(&self, settings: &AppSettings) -> Result<(), PortError>;
}
