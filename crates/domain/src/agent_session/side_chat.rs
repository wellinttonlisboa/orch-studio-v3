//! [`SideChat`] — read-only exploration alongside a session.

use super::agent_session_id::AgentSessionId;
use super::side_chat_id::SideChatId;
use super::side_chat_message::SideChatMessage;

/// Side thread bound to a running agent session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SideChat {
    /// Thread id.
    pub id: SideChatId,
    /// Parent session.
    pub session_id: AgentSessionId,
    /// Ordered messages (does not mutate main session).
    pub messages: Vec<SideChatMessage>,
}
