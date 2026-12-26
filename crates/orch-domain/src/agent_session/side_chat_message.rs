//! [`SideChatMessage`] — one side thread row.

use super::agent_session_message_role::AgentSessionMessageRole;

/// Message in a side exploration thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SideChatMessage {
    /// Role (`user` / `assistant`).
    pub role: AgentSessionMessageRole,
    /// Body text.
    pub content: String,
    /// Created at (Unix ms).
    pub created_at_unix_ms: i64,
}
