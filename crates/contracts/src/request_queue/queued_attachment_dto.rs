//! Wire type of what waits with a request.

use domain::QueuedAttachment;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Something that goes with a queued request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum QueuedAttachmentDto {
    /// A picture.
    Image {
        /// Name of its file.
        name: String,
        /// The file, in base 64.
        data: String,
    },
    /// A text that is not in the project.
    Text {
        /// Name of its file, or empty.
        name: String,
        /// Whether it came from a terminal of the app.
        terminal: bool,
        /// The text.
        text: String,
    },
    /// A file of the project.
    ProjectFile {
        /// Its path in the project.
        path: String,
        /// First and last line, when it is not all of it.
        lines: Option<(u32, u32)>,
    },
    /// A folder of the project.
    ProjectFolder {
        /// Its path in the project.
        path: String,
    },
    /// A card of the board.
    Card {
        /// Id of the card.
        id: String,
        /// Title of the card.
        title: String,
    },
    /// An issue of the tracker.
    Issue {
        /// Number of the issue.
        number: u64,
        /// Title of the issue.
        title: String,
    },
    /// A skill of the project.
    Skill {
        /// Slug of the skill.
        slug: String,
    },
}

impl From<QueuedAttachment> for QueuedAttachmentDto {
    fn from(value: QueuedAttachment) -> Self {
        match value {
            QueuedAttachment::Image { name, data } => Self::Image { name, data },
            QueuedAttachment::Text { name, terminal, text } => Self::Text { name, terminal, text },
            QueuedAttachment::ProjectFile { path, lines } => Self::ProjectFile { path, lines },
            QueuedAttachment::ProjectFolder { path } => Self::ProjectFolder { path },
            QueuedAttachment::Card { id, title } => Self::Card { id, title },
            QueuedAttachment::Issue { number, title } => Self::Issue { number, title },
            QueuedAttachment::Skill { slug } => Self::Skill { slug },
        }
    }
}

impl From<QueuedAttachmentDto> for QueuedAttachment {
    fn from(value: QueuedAttachmentDto) -> Self {
        match value {
            QueuedAttachmentDto::Image { name, data } => Self::Image { name, data },
            QueuedAttachmentDto::Text { name, terminal, text } => {
                Self::Text { name, terminal, text }
            }
            QueuedAttachmentDto::ProjectFile { path, lines } => Self::ProjectFile { path, lines },
            QueuedAttachmentDto::ProjectFolder { path } => Self::ProjectFolder { path },
            QueuedAttachmentDto::Card { id, title } => Self::Card { id, title },
            QueuedAttachmentDto::Issue { number, title } => Self::Issue { number, title },
            QueuedAttachmentDto::Skill { slug } => Self::Skill { slug },
        }
    }
}
