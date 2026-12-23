//! Tauri event payload when installed agents change.

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri_specta::Event;

/// Emitted on the `agents:changed` channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, Event)]
#[tauri_specta(event_name = "agents:changed")]
pub struct AgentsChangedEvent {
    /// RFC3339 instant of the new snapshot.
    pub detected_at: String,
}
