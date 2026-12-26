use orch_domain::UsagePrivacySettings;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// Wire DTO for `UpdateUsagePrivacySettingsBody`.
pub struct UpdateUsagePrivacySettingsBody {
    /// `redact_vault_secrets` wire field.
    pub redact_vault_secrets: bool,
    /// `quota_polling_enabled` wire field.
    pub quota_polling_enabled: bool,
    /// `quota_polling_interval_secs` wire field.
    pub quota_polling_interval_secs: u32,
}

impl From<UpdateUsagePrivacySettingsBody> for UsagePrivacySettings {
    fn from(value: UpdateUsagePrivacySettingsBody) -> Self {
        Self::restore(
            value.redact_vault_secrets,
            value.quota_polling_enabled,
            value.quota_polling_interval_secs,
        )
    }
}
