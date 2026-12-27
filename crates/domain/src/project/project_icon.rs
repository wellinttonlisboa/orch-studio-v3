//! [`ProjectIcon`].

use super::error::ProjectError;
use crate::ImageKind;

const MOST_LETTERS: usize = 2;
/// Some emoji are many characters that show as one.
const MAX_EMOJI_BYTES: usize = 64;
/// The screen makes it small before.
const MAX_IMAGE_BYTES: usize = 64 * 1024;

/// How a project is told from the others at a glance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectIcon {
    /// Letters of its name.
    Initials(ProjectIconText),
    /// An emoji.
    Emoji(ProjectIconText),
    /// A picture.
    Image(ProjectIconImage),
}

/// What is written on an icon, and over which color.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectIconText {
    text: String,
    color: ProjectColor,
}

/// A small picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectIconImage {
    bytes: Vec<u8>,
    kind: ImageKind,
}

/// Colors that go with white letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum ProjectColor {
    Violet,
    Blue,
    Cyan,
    Green,
    Amber,
    Red,
    Pink,
    Slate,
}

impl ProjectColor {
    const ALL: [Self; 8] = [
        Self::Violet,
        Self::Blue,
        Self::Cyan,
        Self::Green,
        Self::Amber,
        Self::Red,
        Self::Pink,
        Self::Slate,
    ];

    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Violet => "violet",
            Self::Blue => "blue",
            Self::Cyan => "cyan",
            Self::Green => "green",
            Self::Amber => "amber",
            Self::Red => "red",
            Self::Pink => "pink",
            Self::Slate => "slate",
        }
    }

    /// Parses a token.
    pub fn parse(raw: &str) -> Result<Self, ProjectError> {
        let own = Self::ALL.into_iter().find(|own| own.as_str() == raw);
        own.ok_or_else(|| ProjectError::InvalidIcon(raw.to_owned()))
    }
}

impl ProjectIcon {
    /// One or two letters.
    pub fn initials(text: &str, color: ProjectColor) -> Result<Self, ProjectError> {
        let text = text.trim();
        if text.is_empty() || text.chars().count() > MOST_LETTERS {
            return Err(ProjectError::InvalidIcon(text.to_owned()));
        }
        Ok(Self::Initials(ProjectIconText { text: text.to_owned(), color }))
    }

    /// One emoji.
    pub fn emoji(text: &str, color: ProjectColor) -> Result<Self, ProjectError> {
        let text = text.trim();
        // Digits begin some of them, so what tells is that there is more than ASCII.
        if text.is_ascii() || text.len() > MAX_EMOJI_BYTES || text.contains(char::is_whitespace) {
            return Err(ProjectError::InvalidIcon(text.to_owned()));
        }
        Ok(Self::Emoji(ProjectIconText { text: text.to_owned(), color }))
    }

    /// A picture, which its bytes tell what is.
    pub fn image(bytes: Vec<u8>) -> Result<Self, ProjectError> {
        if bytes.len() > MAX_IMAGE_BYTES {
            return Err(ProjectError::IconTooLarge);
        }
        let kind = ImageKind::of(&bytes);
        let kind = kind.ok_or_else(|| ProjectError::InvalidIcon(String::new()))?;
        Ok(Self::Image(ProjectIconImage { bytes, kind }))
    }
}

impl ProjectIconText {
    /// What is written.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The color behind it.
    #[must_use]
    pub const fn color(&self) -> ProjectColor {
        self.color
    }
}

impl ProjectIconImage {
    /// The file.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Its format.
    #[must_use]
    pub const fn kind(&self) -> ImageKind {
        self.kind
    }
}

#[cfg(test)]
mod tests {
    use super::{ProjectColor, ProjectIcon};

    #[test]
    fn an_icon_is_small() {
        let color = ProjectColor::parse("violet").expect("color");
        assert!(ProjectIcon::initials("PC", color).is_ok());
        assert!(ProjectIcon::initials("Ação", color).is_err());
        assert!(ProjectIcon::initials(" ", color).is_err());
        assert!(ProjectIcon::emoji("👩‍💻", color).is_ok());
        assert!(ProjectIcon::emoji("1", color).is_err());
        assert!(ProjectIcon::image(b"\x89PNG".to_vec()).is_ok());
        assert!(ProjectIcon::image(b"<svg>".to_vec()).is_err());
        assert!(ProjectColor::parse("beige").is_err());
    }
}
