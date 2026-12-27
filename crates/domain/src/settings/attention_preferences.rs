//! [`AttentionPreferences`] notification toggles.

use std::collections::BTreeMap;

use super::attention_choices::AttentionChoices;
use super::error::SettingsError;

/// User preferences for attention notifications.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttentionPreferences {
    notify_on_needs_you: bool,
    notify_on_gate_failure: bool,
    notify_on_automation_failure: bool,
    projects: BTreeMap<String, AttentionChoices>,
}

impl AttentionPreferences {
    /// Sensible defaults for a new install.
    #[must_use]
    pub fn default_values() -> Self {
        Self {
            notify_on_needs_you: true,
            notify_on_gate_failure: true,
            notify_on_automation_failure: true,
            projects: BTreeMap::new(),
        }
    }

    /// Restores validated preferences.
    pub fn restore(
        notify_on_needs_you: bool,
        notify_on_gate_failure: bool,
        notify_on_automation_failure: bool,
        projects: BTreeMap<String, AttentionChoices>,
    ) -> Result<Self, SettingsError> {
        for id in projects.keys() {
            if id.trim().is_empty() || id.len() > 64 {
                return Err(SettingsError::InvalidPreference("project_id".into()));
            }
        }
        let projects =
            projects.into_iter().filter(|(_, own)| *own != AttentionChoices::default()).collect();
        Ok(Self {
            notify_on_needs_you,
            notify_on_gate_failure,
            notify_on_automation_failure,
            projects,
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

    /// What each project chose, by its id.
    #[must_use]
    pub const fn projects(&self) -> &BTreeMap<String, AttentionChoices> {
        &self.projects
    }
}
