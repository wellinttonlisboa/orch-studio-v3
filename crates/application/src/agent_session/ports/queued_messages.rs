//! [`QueuedMessages`].

use async_trait::async_trait;
use domain::{AgentSessionId, ProjectId, QueuedMessage};

use crate::shared::ports::PortError;

/// Messages that wait for the agents of the conversations. Each change stands alone: the agent may
/// end, and take the first one, while a person changes the others.
#[async_trait]
pub trait QueuedMessages: Send + Sync {
    /// All of a project, in the order of each conversation.
    async fn of_project(&self, project_id: &ProjectId) -> Result<Vec<QueuedMessage>, PortError>;

    /// The ones of a conversation, the next first.
    async fn of(&self, session_id: &AgentSessionId) -> Result<Vec<QueuedMessage>, PortError>;

    /// Puts a message at the end.
    async fn add(&self, project_id: &ProjectId, message: &QueuedMessage) -> Result<(), PortError>;

    /// Changes the text of a message. False when it already went.
    async fn rewrite(
        &self,
        session_id: &AgentSessionId,
        id: &str,
        content: &str,
    ) -> Result<bool, PortError>;

    /// Takes a message out. False when it already went.
    async fn remove(&self, session_id: &AgentSessionId, id: &str) -> Result<bool, PortError>;

    /// Puts the messages in this order. The ones that are not named stay behind.
    async fn reorder(&self, session_id: &AgentSessionId, ids: &[String]) -> Result<(), PortError>;

    /// Takes everything of a conversation out.
    async fn forget(&self, session_id: &AgentSessionId) -> Result<(), PortError>;
}
