//! HTTP DTOs for attention and keyboard shortcut settings.

use orch_application::settings::attention_shortcut_settings::AttentionAndShortcutSettings;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::BTreeMap;

/// Combined attention + shortcut settings payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AttentionShortcutSettingsDto {
    /// Notify when cards need the user.
    pub notify_on_needs_you: bool,
    /// Notify when a verification gate fails.
    pub notify_on_gate_failure: bool,
    /// Notify when an automation run fails.
    pub notify_on_automation_failure: bool,
    /// Project ids excluded from attention notifications.
    pub muted_project_ids: Vec<String>,
    /// Global shortcut chord overrides.
    pub shortcut_bindings: BTreeMap<String, String>,
}

impl From<&AttentionAndShortcutSettings> for AttentionShortcutSettingsDto {
    fn from(value: &AttentionAndShortcutSettings) -> Self {
        Self {
            notify_on_needs_you: value.attention().notify_on_needs_you(),
            notify_on_gate_failure: value.attention().notify_on_gate_failure(),
            notify_on_automation_failure: value.attention().notify_on_automation_failure(),
            muted_project_ids: value.attention().muted_project_ids().to_vec(),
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
    /// Project ids excluded from attention notifications.
    pub muted_project_ids: Vec<String>,
    /// Global shortcut chord overrides.
    pub shortcut_bindings: BTreeMap<String, String>,
}
