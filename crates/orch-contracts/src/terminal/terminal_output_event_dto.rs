//! Terminal streaming event contract for IPC clients.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Payload for terminal output SSE / stream events.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TerminalOutputEventDto {
    /// Active PTY session id.
    pub session_id: String,
    /// UTF-8 terminal output chunk.
    pub data: String,
}
