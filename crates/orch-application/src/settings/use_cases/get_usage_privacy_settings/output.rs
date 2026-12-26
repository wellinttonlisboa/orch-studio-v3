//! [`GetUsagePrivacySettingsOutput`].

use orch_domain::UsagePrivacySettings;

/// Loaded usage privacy settings.
#[derive(Debug, Clone)]
pub struct GetUsagePrivacySettingsOutput {
    /// `settings` input.
    pub settings: UsagePrivacySettings,
}
