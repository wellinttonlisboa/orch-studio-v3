//! [`ReadMessageImageHandler`].

use domain::{
    AgentSessionId, AgentSessionMessage, ImageKind, MessageAttachment, ProjectId, QueuedMessage,
};

use crate::agent_session::ports::{AgentSessionRepository, AttachmentStore, QueuedMessages};
use crate::shared::ports::PortError;

/// A picture of a conversation.
pub struct ReadMessageImageQuery {
    /// Registered project id.
    pub project_id: String,
    /// Session id.
    pub session_id: String,
    /// Which one.
    pub attachment_id: String,
}

/// Reads the pictures of the messages, for the screen.
pub struct ReadMessageImageHandler<'a> {
    sessions: &'a dyn AgentSessionRepository,
    queue: &'a dyn QueuedMessages,
    store: &'a dyn AttachmentStore,
}

impl<'a> ReadMessageImageHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        sessions: &'a dyn AgentSessionRepository,
        queue: &'a dyn QueuedMessages,
        store: &'a dyn AttachmentStore,
    ) -> Self {
        Self { sessions, queue, store }
    }

    /// Gives only what is a picture of a message of that conversation.
    pub async fn handle(
        &self,
        query: ReadMessageImageQuery,
    ) -> Result<(ImageKind, Vec<u8>), PortError> {
        let missing = || PortError::missing("attachment.not_found", "");
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let session_id = AgentSessionId::new(query.session_id).map_err(PortError::rejected)?;
        let session = self.sessions.get(&project_id, &session_id).await?.ok_or_else(missing)?;
        let queue = self.queue.of(&session_id).await?;
        let said = session.messages().iter().flat_map(AgentSessionMessage::attachments);
        let mut all = said.chain(queue.iter().flat_map(QueuedMessage::attachments));
        let kind = all.find_map(|own| match own {
            MessageAttachment::Image { id, kind, .. } if *id == query.attachment_id => Some(*kind),
            _ => None,
        });
        let kind = kind.ok_or_else(missing)?;
        Ok((kind, self.store.read(&session_id, &query.attachment_id).await?))
    }
}
