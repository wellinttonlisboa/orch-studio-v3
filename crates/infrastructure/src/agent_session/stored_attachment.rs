//! What came with a message, as it is kept.

use domain::{ImageKind, MessageAttachment, TextOrigin};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StoredAttachment {
    Image { id: String, name: String, media_type: String },
    Text { id: String, name: String, terminal: bool, lines: u32 },
    ProjectFile { path: String, lines: Option<(u32, u32)> },
    ProjectFolder { path: String },
    Card { id: String, title: String },
    Issue { number: u64, title: String },
    Skill { slug: String },
}

impl From<MessageAttachment> for StoredAttachment {
    fn from(own: MessageAttachment) -> Self {
        match own {
            MessageAttachment::Image { id, name, kind } => {
                Self::Image { id, name, media_type: kind.media_type().to_owned() }
            }
            MessageAttachment::Text { id, name, origin, lines } => {
                Self::Text { id, name, terminal: origin == TextOrigin::Terminal, lines }
            }
            MessageAttachment::ProjectFile { path, lines } => Self::ProjectFile { path, lines },
            MessageAttachment::ProjectFolder { path } => Self::ProjectFolder { path },
            MessageAttachment::Card { id, title } => Self::Card { id, title },
            MessageAttachment::Issue { number, title } => Self::Issue { number, title },
            MessageAttachment::Skill { slug } => Self::Skill { slug },
        }
    }
}

impl StoredAttachment {
    /// Nothing for a picture of a format that this version does not know.
    pub fn read(self) -> Option<MessageAttachment> {
        Some(match self {
            Self::Image { id, name, media_type } => {
                let kind = ImageKind::from_media_type(&media_type)?;
                MessageAttachment::Image { id, name, kind }
            }
            Self::Text { id, name, terminal, lines } => {
                let origin = if terminal { TextOrigin::Terminal } else { TextOrigin::Computer };
                MessageAttachment::Text { id, name, origin, lines }
            }
            Self::ProjectFile { path, lines } => MessageAttachment::ProjectFile { path, lines },
            Self::ProjectFolder { path } => MessageAttachment::ProjectFolder { path },
            Self::Card { id, title } => MessageAttachment::Card { id, title },
            Self::Issue { number, title } => MessageAttachment::Issue { number, title },
            Self::Skill { slug } => MessageAttachment::Skill { slug },
        })
    }
}
