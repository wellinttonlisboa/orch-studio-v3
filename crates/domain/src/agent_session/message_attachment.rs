//! [`MessageAttachment`].

/// What a person puts beside the words of a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageAttachment {
    /// A picture, kept with the conversation.
    Image {
        /// Its name in the conversation.
        id: String,
        /// Name that the person knows it by.
        name: String,
        /// Its format.
        kind: ImageKind,
    },
    /// A text, kept with the conversation.
    Text {
        /// Its name in the conversation.
        id: String,
        /// Name that the person knows it by. Empty for a piece of a terminal.
        name: String,
        /// Where it came from.
        origin: TextOrigin,
        /// How many lines it has.
        lines: u32,
    },
    /// A file of the project, read when the message goes.
    ProjectFile {
        /// Its path in the project.
        path: String,
        /// First and last line, when it is not all of it.
        lines: Option<(u32, u32)>,
    },
    /// A folder of the project. The agent only gets its path.
    ProjectFolder {
        /// Its path in the project.
        path: String,
    },
    /// A card of the board, read when the message goes.
    Card {
        /// Id of the card.
        id: String,
        /// Title when the person picked it.
        title: String,
    },
    /// An issue of the tracker, read when the message goes.
    Issue {
        /// Its number in the tracker.
        number: u64,
        /// Title when the person picked it.
        title: String,
    },
    /// A skill that the agent follows for this message.
    Skill {
        /// Its name.
        slug: String,
    },
}

/// Where a text came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextOrigin {
    /// A file of the computer of the person.
    Computer,
    /// What a terminal of the app shows.
    Terminal,
}

/// Formats of pictures that every model reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageKind {
    /// PNG.
    Png,
    /// JPEG.
    Jpeg,
    /// GIF.
    Gif,
    /// WebP.
    Webp,
}

impl ImageKind {
    /// Tells the format by how the file begins, whatever its name says.
    #[must_use]
    pub fn of(bytes: &[u8]) -> Option<Self> {
        match bytes {
            [0x89, b'P', b'N', b'G', ..] => Some(Self::Png),
            [0xff, 0xd8, 0xff, ..] => Some(Self::Jpeg),
            [b'G', b'I', b'F', b'8', ..] => Some(Self::Gif),
            [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some(Self::Webp),
            _ => None,
        }
    }

    /// Its media type.
    #[must_use]
    pub const fn media_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Gif => "image/gif",
            Self::Webp => "image/webp",
        }
    }

    /// Parses a media type.
    #[must_use]
    pub fn from_media_type(raw: &str) -> Option<Self> {
        [Self::Png, Self::Jpeg, Self::Gif, Self::Webp]
            .into_iter()
            .find(|own| own.media_type() == raw)
    }
}

impl MessageAttachment {
    /// How it is called where only its name fits.
    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Self::Image { name, .. } | Self::Text { name, .. } if !name.is_empty() => name.clone(),
            Self::Image { .. } => "image".to_owned(),
            Self::Text { .. } => "terminal output".to_owned(),
            Self::ProjectFile { path, .. } | Self::ProjectFolder { path } => path.clone(),
            Self::Card { title, .. } => format!("card \"{title}\""),
            Self::Issue { number, .. } => format!("issue #{number}"),
            Self::Skill { slug } => format!("skill {slug}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ImageKind;

    #[test]
    fn a_picture_is_told_by_its_bytes() {
        assert_eq!(ImageKind::of(b"\x89PNG\r\n"), Some(ImageKind::Png));
        assert_eq!(ImageKind::of(b"RIFF1234WEBPVP8 "), Some(ImageKind::Webp));
        assert_eq!(ImageKind::of(b"<svg onload=alert(1)>"), None);
        assert_eq!(ImageKind::from_media_type("image/gif"), Some(ImageKind::Gif));
    }
}
