//! [`UsagePrivacySettingsRepository`] persistence port.

use orch_domain::UsagePrivacySettings;

use crate::shared::ports::PortError;

/// Machine-wide usage & privacy preferences (config-dir isolated).
#[async_trait::async_trait]
pub trait UsagePrivacySettingsRepository: Send + Sync {
    /// Loads settings or defaults when missing.
    async fn load(&self) -> Result<UsagePrivacySettings, PortError>;

    /// Persists settings atomically.
    async fn save(&self, settings: &UsagePrivacySettings) -> Result<(), PortError>;
}
