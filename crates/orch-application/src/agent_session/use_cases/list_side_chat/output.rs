//! List side chat output.

use orch_domain::SideChatMessage;

/// Side thread messages.
pub struct ListSideChatOutput {
    /// Messages oldest-first.
    pub messages: Vec<SideChatMessage>,
}
