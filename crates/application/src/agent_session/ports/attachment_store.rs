//! [`AttachmentStore`].

use async_trait::async_trait;
use domain::AgentSessionId;

use crate::shared::ports::PortError;

/// Files that came with the messages of the conversations. They go away with them.
#[async_trait]
pub trait AttachmentStore: Send + Sync {
    /// Keeps a file, and gives the name that finds it.
    async fn keep(&self, session_id: &AgentSessionId, bytes: Vec<u8>) -> Result<String, PortError>;

    /// Reads a file.
    async fn read(&self, session_id: &AgentSessionId, id: &str) -> Result<Vec<u8>, PortError>;

    /// Where a file is on this computer.
    fn place(&self, session_id: &AgentSessionId, id: &str) -> Result<String, PortError>;

    /// Removes everything of a conversation.
    async fn forget(&self, session_id: &AgentSessionId) -> Result<(), PortError>;
}
