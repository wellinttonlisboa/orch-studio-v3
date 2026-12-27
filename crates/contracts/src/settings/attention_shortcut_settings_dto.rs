//! HTTP DTOs for attention and keyboard shortcut settings.

use application::settings::attention_shortcut_settings::AttentionAndShortcutSettings;
use domain::AttentionChoices;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::BTreeMap;

/// Notices of a project. A missing one follows the general choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AttentionChoicesDto {
    /// Cards that need the person.
    pub needs_you: Option<bool>,
    /// Checks that fail.
    pub gate_failure: Option<bool>,
    /// Automations that fail.
    pub automation_failure: Option<bool>,
}

impl From<&AttentionChoices> for AttentionChoicesDto {
    fn from(value: &AttentionChoices) -> Self {
        Self {
            needs_you: value.needs_you,
            gate_failure: value.gate_failure,
            automation_failure: value.automation_failure,
        }
    }
}

impl From<AttentionChoicesDto> for AttentionChoices {
    fn from(value: AttentionChoicesDto) -> Self {
        Self {
            needs_you: value.needs_you,
            gate_failure: value.gate_failure,
            automation_failure: value.automation_failure,
        }
    }
}

/// Combined attention + shortcut settings payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AttentionShortcutSettingsDto {
    /// Notify when cards need the user.
    pub notify_on_needs_you: bool,
    /// Notify when a verification gate fails.
    pub notify_on_gate_failure: bool,
    /// Notify when an automation run fails.
    pub notify_on_automation_failure: bool,
    /// What each project chose, by its id.
    pub projects: BTreeMap<String, AttentionChoicesDto>,
    /// Global shortcut chord overrides.
    pub shortcut_bindings: BTreeMap<String, String>,
}

impl From<&AttentionAndShortcutSettings> for AttentionShortcutSettingsDto {
    fn from(value: &AttentionAndShortcutSettings) -> Self {
        Self {
            notify_on_needs_you: value.attention().notify_on_needs_you(),
            notify_on_gate_failure: value.attention().notify_on_gate_failure(),
            notify_on_automation_failure: value.attention().notify_on_automation_failure(),
            projects: value
                .attention()
                .projects()
                .iter()
                .map(|(id, own)| (id.clone(), AttentionChoicesDto::from(own)))
                .collect(),
            shortcut_bindings: value.shortcuts().bindings().clone(),
        }
    }
}

/// Request body for updating attention + shortcut settings.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct UpdateAttentionShortcutSettingsBody {
    /// Notify when cards need the user.
    pub notify_on_needs_you: bool,
    /// Notify when a verification gate fails.
    pub notify_on_gate_failure: bool,
    /// Notify when an automation run fails.
    pub notify_on_automation_failure: bool,
    /// What each project chose, by its id.
    pub projects: BTreeMap<String, AttentionChoicesDto>,
    /// Global shortcut chord overrides.
    pub shortcut_bindings: BTreeMap<String, String>,
}
