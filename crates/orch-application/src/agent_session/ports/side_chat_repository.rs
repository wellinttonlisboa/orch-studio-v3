//! [`SideChatRepository`] persistence port.

use async_trait::async_trait;
use orch_domain::{AgentSessionId, SideChatMessage};

use crate::shared::ports::PortError;

/// Side thread messages isolated from the main session transcript.
#[async_trait]
pub trait SideChatRepository: Send + Sync {
    /// Lists messages for a session side thread.
    async fn list(&self, session_id: &AgentSessionId) -> Result<Vec<SideChatMessage>, PortError>;

    /// Appends one side message.
    async fn append(
        &self,
        session_id: &AgentSessionId,
        message: &SideChatMessage,
    ) -> Result<(), PortError>;
}
