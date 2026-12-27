//! [`EditMessageQueueHandler`].

use domain::{AgentSessionId, QueuedMessage};

use crate::agent_session::ports::QueuedMessages;
use crate::shared::ports::PortError;

/// What a person changes in the messages that wait.
pub enum MessageQueueEdit {
    /// Another text for a message.
    Rewrite {
        /// Which one.
        id: String,
        /// The new text.
        content: String,
    },
    /// A message does not go anymore.
    Remove {
        /// Which one.
        id: String,
    },
    /// Another order, with the next one first.
    Reorder {
        /// The messages.
        ids: Vec<String>,
    },
}

/// Changes the queue of a conversation.
pub struct EditMessageQueueHandler<'a> {
    queue: &'a dyn QueuedMessages,
}

impl<'a> EditMessageQueueHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(queue: &'a dyn QueuedMessages) -> Self {
        Self { queue }
    }

    /// Fails when the message already went.
    pub async fn handle(
        &self,
        session_id: String,
        edit: MessageQueueEdit,
    ) -> Result<(), PortError> {
        let session_id = AgentSessionId::new(session_id).map_err(PortError::rejected)?;
        let found = match edit {
            MessageQueueEdit::Rewrite { id, content } => {
                let content = QueuedMessage::content_of(&content).map_err(PortError::rejected)?;
                self.queue.rewrite(&session_id, &id, &content).await?
            }
            MessageQueueEdit::Remove { id } => self.queue.remove(&session_id, &id).await?,
            MessageQueueEdit::Reorder { ids } => {
                self.queue.reorder(&session_id, &ids).await?;
                true
            }
        };
        if found { Ok(()) } else { Err(PortError::missing("session.queued_message_gone", "")) }
    }
}
