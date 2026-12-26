//! [`UpdateUsagePrivacySettingsQuery`].

use orch_domain::UsagePrivacySettings;

/// Persists usage privacy settings.
#[derive(Debug, Clone)]
pub struct UpdateUsagePrivacySettingsQuery {
    /// `settings` input.
    pub settings: UsagePrivacySettings,
}
