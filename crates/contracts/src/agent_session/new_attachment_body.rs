//! What a person sends with a message.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Something that goes with a message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum NewAttachmentBody {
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
