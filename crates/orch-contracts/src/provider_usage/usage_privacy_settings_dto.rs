use orch_domain::UsagePrivacySettings;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// Wire DTO for `UsagePrivacySettingsDto`.
pub struct UsagePrivacySettingsDto {
    /// `redact_vault_secrets` wire field.
    pub redact_vault_secrets: bool,
    /// `quota_polling_enabled` wire field.
    pub quota_polling_enabled: bool,
    /// `quota_polling_interval_secs` wire field.
    pub quota_polling_interval_secs: u32,
}

impl From<&UsagePrivacySettings> for UsagePrivacySettingsDto {
    fn from(value: &UsagePrivacySettings) -> Self {
        Self {
            redact_vault_secrets: value.redact_vault_secrets(),
            quota_polling_enabled: value.quota_polling_enabled(),
            quota_polling_interval_secs: value.quota_polling_interval_secs(),
        }
    }
}
