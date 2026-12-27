//! Message that waits for the agent of a conversation.

use domain::QueuedMessage;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::message_attachment_dto::MessageAttachmentDto;

/// It goes when the agent ends what it is doing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct QueuedMessageDto {
    /// Tells it from the others.
    pub id: String,
    /// What it says.
    pub content: String,
    /// CLI that answers it.
    pub provider_slug: String,
    /// `read_only`, `workspace_write`, or `approval_required`.
    pub permission_ceiling: String,
    /// What came with it.
    pub attachments: Vec<MessageAttachmentDto>,
}

impl From<QueuedMessage> for QueuedMessageDto {
    fn from(own: QueuedMessage) -> Self {
        Self {
            id: own.id().to_owned(),
            content: own.content().to_owned(),
            provider_slug: own.provider_slug().to_owned(),
            permission_ceiling: own.permission_ceiling().as_str().to_owned(),
            attachments: own.attachments().iter().cloned().map(Into::into).collect(),
        }
    }
}
