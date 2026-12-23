//! Query output for updated app settings.

use orch_domain::AppSettings;

/// Saved settings.
pub struct UpdateSettingsOutput {
    /// Persisted settings aggregate.
    pub settings: AppSettings,
}
