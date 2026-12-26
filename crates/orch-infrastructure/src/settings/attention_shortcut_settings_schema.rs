//! JSON schema for attention + shortcut settings.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct StoredAttentionShortcutSettings {
    pub notify_on_needs_you: bool,
    pub notify_on_gate_failure: bool,
    pub notify_on_automation_failure: bool,
    pub muted_project_ids: Vec<String>,
    pub shortcut_bindings: BTreeMap<String, String>,
}
