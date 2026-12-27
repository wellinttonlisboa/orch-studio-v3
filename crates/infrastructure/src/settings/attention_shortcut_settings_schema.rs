//! JSON schema for attention + shortcut settings.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Notices of a project.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub(super) struct StoredAttentionChoices {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_you: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate_failure: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub automation_failure: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct StoredAttentionShortcutSettings {
    pub notify_on_needs_you: bool,
    pub notify_on_gate_failure: bool,
    pub notify_on_automation_failure: bool,
    #[serde(default)]
    pub projects: BTreeMap<String, StoredAttentionChoices>,
    pub shortcut_bindings: BTreeMap<String, String>,
}
