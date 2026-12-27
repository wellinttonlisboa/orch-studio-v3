//! JSON schema for [`UsagePrivacySettings`] persistence.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredUsagePrivacySettings {
    pub redact_vault_secrets: bool,
    pub quota_polling_enabled: bool,
    pub quota_polling_interval_secs: u32,
    /// Whether the history of the CLIs may be read. None until the person answers.
    #[serde(default)]
    pub cli_history_allowed: Option<bool>,
}
