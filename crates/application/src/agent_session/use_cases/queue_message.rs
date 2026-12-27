//! [`QueueMessageHandler`].

use domain::{AgentRunOwner, AgentSessionId, PermissionCeiling, ProjectId, QueuedMessage};

use crate::agent_run::ports::{AgentRunEnds, AgentRunRegistry};
use crate::agent_session::NewAttachment;
use crate::agent_session::new_attachment::keep_attachments;
use crate::agent_session::ports::{AgentSessionRepository, AttachmentStore, QueuedMessages};
use crate::shared::ports::{Clock, PortError, domain_unix_ms};
use crate::shared::unique_entity_id::unique_entity_id;

/// A message for when the agent ends.
pub struct QueueMessageQuery {
    /// Registered project id.
    pub project_id: String,
    /// Target session id.
    pub session_id: String,
    /// What it says.
    pub content: String,
    /// What comes with it.
    pub attachments: Vec<NewAttachment>,
    /// CLI that answers it.
    pub provider_slug: String,
    /// What the agent may do without asking.
    pub permission_ceiling: String,
}

/// Puts a message in the queue of a conversation.
pub struct QueueMessageHandler<'a> {
    sessions: &'a dyn AgentSessionRepository,
    queue: &'a dyn QueuedMessages,
    store: &'a dyn AttachmentStore,
    runs: &'a dyn AgentRunRegistry,
    ends: &'a dyn AgentRunEnds,
    clock: &'a dyn Clock,
}

impl<'a> QueueMessageHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        sessions: &'a dyn AgentSessionRepository,
        queue: &'a dyn QueuedMessages,
        store: &'a dyn AttachmentStore,
        runs: &'a dyn AgentRunRegistry,
        ends: &'a dyn AgentRunEnds,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { sessions, queue, store, runs, ends, clock }
    }

    /// The agent may have ended while the person wrote: then the message goes at once.
    pub async fn handle(&self, query: QueueMessageQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let session_id = AgentSessionId::new(query.session_id).map_err(PortError::rejected)?;
        let known = self.sessions.get(&project_id, &session_id).await?;
        known.ok_or_else(|| PortError::missing("session.not_found", ""))?;
        let ceiling = PermissionCeiling::from_str_token(&query.permission_ceiling);
        let message = QueuedMessage::new(
            unique_entity_id("queued", domain_unix_ms(self.clock)?),
            session_id.clone(),
            &query.content,
            query.provider_slug,
            ceiling.map_err(PortError::rejected)?,
        )
        .map_err(PortError::rejected)?;
        let attachments = keep_attachments(self.store, &session_id, query.attachments).await?;
        let message = message.with(attachments);
        self.queue.add(&project_id, &message).await?;
        let owner = AgentRunOwner::Conversation(session_id);
        if self.runs.active(&project_id, &owner).await?.is_none() {
            self.ends.tell(&project_id, &owner);
        }
        Ok(())
    }
}
