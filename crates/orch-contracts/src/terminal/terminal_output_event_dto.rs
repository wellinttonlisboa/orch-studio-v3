//! Terminal streaming event contract for IPC clients.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Payload for terminal output events (Tauri `emit` / frontend listeners).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TerminalOutputEventDto {
    /// Active PTY session id.
    pub session_id: String,
    /// UTF-8 terminal output chunk.
    pub data: String,
}
