//! [`AttentionPreferences`] notification toggles.

use super::error::SettingsError;

/// User preferences for attention notifications.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttentionPreferences {
    notify_on_needs_you: bool,
    notify_on_gate_failure: bool,
    notify_on_automation_failure: bool,
    muted_project_ids: Vec<String>,
}

impl AttentionPreferences {
    /// Sensible defaults for a new install.
    #[must_use]
    pub fn default_values() -> Self {
        Self {
            notify_on_needs_you: true,
            notify_on_gate_failure: true,
            notify_on_automation_failure: true,
            muted_project_ids: Vec::new(),
        }
    }

    /// Restores validated preferences.
    pub fn restore(
        notify_on_needs_you: bool,
        notify_on_gate_failure: bool,
        notify_on_automation_failure: bool,
        muted_project_ids: Vec<String>,
    ) -> Result<Self, SettingsError> {
        for id in &muted_project_ids {
            if id.trim().is_empty() || id.len() > 64 {
                return Err(SettingsError::InvalidPreference("muted_project_id".into()));
            }
        }
        Ok(Self {
            notify_on_needs_you,
            notify_on_gate_failure,
            notify_on_automation_failure,
            muted_project_ids,
        })
    }

    /// When true, surface needs-you attention items.
    #[must_use]
    pub const fn notify_on_needs_you(&self) -> bool {
        self.notify_on_needs_you
    }

    /// When true, notify on blocked gate evaluations.
    #[must_use]
    pub const fn notify_on_gate_failure(&self) -> bool {
        self.notify_on_gate_failure
    }

    /// When true, notify when automations fail.
    #[must_use]
    pub const fn notify_on_automation_failure(&self) -> bool {
        self.notify_on_automation_failure
    }

    /// Project ids excluded from attention notifications.
    #[must_use]
    pub fn muted_project_ids(&self) -> &[String] {
        &self.muted_project_ids
    }
}
