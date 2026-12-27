//! [`MemoryUse`].

use super::MemoryId;
use crate::agent_run::AgentRunOwner;

/// That something was reminded of a memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryUse {
    /// The memory.
    pub memory_id: MemoryId,
    /// The card or the conversation.
    pub owner: AgentRunOwner,
    /// How many times.
    pub times: u32,
    /// The last one.
    pub last_at_unix_ms: i64,
}
