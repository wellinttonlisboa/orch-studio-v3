//! [`UsagePrivacySettings`] for spend telemetry and vault redaction.

/// Default quota poll interval (five minutes).
pub const DEFAULT_QUOTA_POLL_INTERVAL_SECS: u32 = 300;

/// Whether the app may read what the CLIs keep of the work of the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CliHistoryPermission {
    /// The person has not answered yet.
    #[default]
    NotAsked,
    /// It may be read.
    Allowed,
    /// It must not be read.
    Refused,
}

impl CliHistoryPermission {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotAsked => "not_asked",
            Self::Allowed => "allowed",
            Self::Refused => "refused",
        }
    }
}

/// Machine-wide usage & privacy toggles (config-dir isolated).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsagePrivacySettings {
    redact_vault_secrets: bool,
    quota_polling_enabled: bool,
    quota_polling_interval_secs: u32,
    cli_history: CliHistoryPermission,
}

impl UsagePrivacySettings {
    /// Default: redact secrets, poll quotas on a five-minute cadence.
    #[must_use]
    pub fn default_values() -> Self {
        Self {
            redact_vault_secrets: true,
            quota_polling_enabled: true,
            quota_polling_interval_secs: DEFAULT_QUOTA_POLL_INTERVAL_SECS,
            cli_history: CliHistoryPermission::NotAsked,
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
            cli_history: CliHistoryPermission::NotAsked,
        }
    }

    /// The same settings with another answer about the history of the CLIs.
    #[must_use]
    pub const fn with_cli_history(mut self, permission: CliHistoryPermission) -> Self {
        self.cli_history = permission;
        self
    }

    /// Whether the history of the CLIs may be read.
    #[must_use]
    pub const fn cli_history(&self) -> CliHistoryPermission {
        self.cli_history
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
