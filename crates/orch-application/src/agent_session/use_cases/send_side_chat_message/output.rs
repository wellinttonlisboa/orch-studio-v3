//! Send side chat output.

use orch_domain::SideChatMessage;

/// Updated side thread tail.
pub struct SendSideChatMessageOutput {
    /// All side messages including echo.
    pub messages: Vec<SideChatMessage>,
}
