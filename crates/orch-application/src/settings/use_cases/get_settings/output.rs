//! Query output for app settings.

use orch_domain::AppSettings;

/// Loaded app settings.
pub struct GetSettingsOutput {
    /// Settings aggregate.
    pub settings: AppSettings,
}
