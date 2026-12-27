//! Stream payload when installed agents change.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Server-sent / broadcast payload for agent rescan notifications.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentsChangedEvent {
    /// RFC3339 instant of the new snapshot.
    pub detected_at: String,
}
