//! [`QueuedMessage`].

use super::agent_session_id::AgentSessionId;
use super::error::AgentSessionError;
use super::message_attachment::MessageAttachment;
use crate::agent_profile::PermissionCeiling;

/// A message that a person wrote while the agent worked. It goes when the agent ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedMessage {
    id: String,
    session_id: AgentSessionId,
    content: String,
    provider_slug: String,
    permission_ceiling: PermissionCeiling,
    attachments: Vec<MessageAttachment>,
}

impl QueuedMessage {
    /// Constructs a message with something in it.
    pub fn new(
        id: String,
        session_id: AgentSessionId,
        content: &str,
        provider_slug: String,
        permission_ceiling: PermissionCeiling,
    ) -> Result<Self, AgentSessionError> {
        let content = Self::content_of(content)?;
        Ok(Self {
            id,
            session_id,
            content,
            provider_slug,
            permission_ceiling,
            attachments: Vec::new(),
        })
    }

    /// Puts what the person attached beside the words.
    #[must_use]
    pub fn with(mut self, attachments: Vec<MessageAttachment>) -> Self {
        self.attachments = attachments;
        self
    }

    /// What the person attached.
    #[must_use]
    pub fn attachments(&self) -> &[MessageAttachment] {
        &self.attachments
    }

    /// The text of a message as it is kept.
    pub fn content_of(written: &str) -> Result<String, AgentSessionError> {
        let content = written.trim();
        if content.is_empty() {
            return Err(AgentSessionError::InvalidMessageContent);
        }
        Ok(content.to_owned())
    }

    /// Tells it from the others.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Conversation that it goes to.
    #[must_use]
    pub const fn session_id(&self) -> &AgentSessionId {
        &self.session_id
    }

    /// What it says.
    #[must_use]
    pub fn content(&self) -> &str {
        &self.content
    }

    /// CLI that answers it.
    #[must_use]
    pub fn provider_slug(&self) -> &str {
        &self.provider_slug
    }

    /// What the agent may do without asking.
    #[must_use]
    pub const fn permission_ceiling(&self) -> PermissionCeiling {
        self.permission_ceiling
    }
}
