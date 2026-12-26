//! [`UpdateAttentionAndShortcutSettingsQuery`].

use std::collections::BTreeMap;

/// Incoming settings update from the driving adapter.
#[derive(Debug, Clone)]
pub struct UpdateAttentionAndShortcutSettingsQuery {
    /// Whether to surface needs-you attention items.
    pub notify_on_needs_you: bool,
    /// Whether to surface verification gate failures.
    pub notify_on_gate_failure: bool,
    /// Whether to surface automation failures.
    pub notify_on_automation_failure: bool,
    /// Projects excluded from attention notifications.
    pub muted_project_ids: Vec<String>,
    /// Chord overrides keyed by shortcut id.
    pub shortcut_bindings: BTreeMap<String, String>,
}
