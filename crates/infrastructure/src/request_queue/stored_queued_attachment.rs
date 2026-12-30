//! JSON of what waits with a request.

use domain::QueuedAttachment;
use serde::{Deserialize, Serialize};

/// One attachment of a queued request.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum StoredQueuedAttachment {
    Image { name: String, data: String },
    Text { name: String, terminal: bool, text: String },
    ProjectFile { path: String, lines: Option<(u32, u32)> },
    ProjectFolder { path: String },
    Card { id: String, title: String },
    Issue { number: u64, title: String },
    Skill { slug: String },
}

impl From<&QueuedAttachment> for StoredQueuedAttachment {
    fn from(value: &QueuedAttachment) -> Self {
        match value {
            QueuedAttachment::Image { name, data } => {
                Self::Image { name: name.clone(), data: data.clone() }
            }
            QueuedAttachment::Text { name, terminal, text } => {
                Self::Text { name: name.clone(), terminal: *terminal, text: text.clone() }
            }
            QueuedAttachment::ProjectFile { path, lines } => {
                Self::ProjectFile { path: path.clone(), lines: *lines }
            }
            QueuedAttachment::ProjectFolder { path } => Self::ProjectFolder { path: path.clone() },
            QueuedAttachment::Card { id, title } => {
                Self::Card { id: id.clone(), title: title.clone() }
            }
            QueuedAttachment::Issue { number, title } => {
                Self::Issue { number: *number, title: title.clone() }
            }
            QueuedAttachment::Skill { slug } => Self::Skill { slug: slug.clone() },
        }
    }
}

impl From<StoredQueuedAttachment> for QueuedAttachment {
    fn from(value: StoredQueuedAttachment) -> Self {
        match value {
            StoredQueuedAttachment::Image { name, data } => Self::Image { name, data },
            StoredQueuedAttachment::Text { name, terminal, text } => {
                Self::Text { name, terminal, text }
            }
            StoredQueuedAttachment::ProjectFile { path, lines } => {
                Self::ProjectFile { path, lines }
            }
            StoredQueuedAttachment::ProjectFolder { path } => Self::ProjectFolder { path },
            StoredQueuedAttachment::Card { id, title } => Self::Card { id, title },
            StoredQueuedAttachment::Issue { number, title } => Self::Issue { number, title },
            StoredQueuedAttachment::Skill { slug } => Self::Skill { slug },
        }
    }
}
