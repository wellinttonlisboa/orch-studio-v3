//! What a person puts beside the words of a message.

use domain::{MessageAttachment, TextOrigin};
use serde::{Deserialize, Serialize};
use specta::Type;

/// Something that came with a message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MessageAttachmentDto {
    /// A picture.
    Image {
        /// Finds it in the conversation.
        id: String,
        /// Name of its file.
        name: String,
    },
    /// A text that is not in the project.
    Text {
        /// Name of its file, or empty.
        name: String,
        /// Whether it came from a terminal of the app.
        terminal: bool,
        /// How many lines it has.
        lines: u32,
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
        /// Its title.
        title: String,
    },
    /// An issue of the tracker.
    Issue {
        /// Its number in the tracker.
        #[specta(type = f64)]
        number: u64,
        /// Its title.
        title: String,
    },
    /// A skill.
    Skill {
        /// Its name.
        slug: String,
    },
}

impl From<MessageAttachment> for MessageAttachmentDto {
    fn from(own: MessageAttachment) -> Self {
        match own {
            MessageAttachment::Image { id, name, .. } => Self::Image { id, name },
            MessageAttachment::Text { name, origin, lines, .. } => {
                Self::Text { name, terminal: origin == TextOrigin::Terminal, lines }
            }
            MessageAttachment::ProjectFile { path, lines } => Self::ProjectFile { path, lines },
            MessageAttachment::ProjectFolder { path } => Self::ProjectFolder { path },
            MessageAttachment::Card { id, title } => Self::Card { id, title },
            MessageAttachment::Issue { number, title } => Self::Issue { number, title },
            MessageAttachment::Skill { slug } => Self::Skill { slug },
        }
    }
}
