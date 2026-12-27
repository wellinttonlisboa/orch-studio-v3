//! [`UsagePrivacySettings`] for spend telemetry and vault redaction.

/// Default quota poll interval (five minutes).
pub const DEFAULT_QUOTA_POLL_INTERVAL_SECS: u32 = 300;

/// Machine-wide usage & privacy toggles (config-dir isolated).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsagePrivacySettings {
    redact_vault_secrets: bool,
    quota_polling_enabled: bool,
    quota_polling_interval_secs: u32,
}

impl UsagePrivacySettings {
    /// Default: redact secrets, poll quotas on a five-minute cadence.
    #[must_use]
    pub fn default_values() -> Self {
        Self {
            redact_vault_secrets: true,
            quota_polling_enabled: true,
            quota_polling_interval_secs: DEFAULT_QUOTA_POLL_INTERVAL_SECS,
        }
    }

    /// Restores validated settings.
    pub fn restore(
        redact_vault_secrets: bool,
        quota_polling_enabled: bool,
        quota_polling_interval_secs: u32,
    ) -> Self {
        Self {
            redact_vault_secrets,
            quota_polling_enabled,
            quota_polling_interval_secs: quota_polling_interval_secs.max(60),
        }
    }

    /// Whether vault literals are redacted before journal persistence.
    #[must_use]
    pub const fn redact_vault_secrets(&self) -> bool {
        self.redact_vault_secrets
    }

    /// Whether background CLI quota polling is enabled.
    #[must_use]
    pub const fn quota_polling_enabled(&self) -> bool {
        self.quota_polling_enabled
    }

    /// Minimum seconds between quota poll attempts.
    #[must_use]
    pub const fn quota_polling_interval_secs(&self) -> u32 {
        self.quota_polling_interval_secs
    }
}
