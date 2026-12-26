//! [`UpdateAttentionAndShortcutSettingsQuery`].

use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct UpdateAttentionAndShortcutSettingsQuery {
    pub notify_on_needs_you: bool,
    pub notify_on_gate_failure: bool,
    pub notify_on_automation_failure: bool,
    pub muted_project_ids: Vec<String>,
    pub shortcut_bindings: BTreeMap<String, String>,
}
