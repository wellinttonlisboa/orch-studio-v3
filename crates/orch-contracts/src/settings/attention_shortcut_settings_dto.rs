#![allow(missing_docs)]

use orch_application::settings::attention_shortcut_settings::AttentionAndShortcutSettings;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AttentionShortcutSettingsDto {
    pub notify_on_needs_you: bool,
    pub notify_on_gate_failure: bool,
    pub notify_on_automation_failure: bool,
    pub muted_project_ids: Vec<String>,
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

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct UpdateAttentionShortcutSettingsBody {
    pub notify_on_needs_you: bool,
    pub notify_on_gate_failure: bool,
    pub notify_on_automation_failure: bool,
    pub muted_project_ids: Vec<String>,
    pub shortcut_bindings: BTreeMap<String, String>,
}
