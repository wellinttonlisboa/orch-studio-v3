//! [`MemoryOwner`].

use super::KnowledgeError;

/// Who has a memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryOwner {
    /// Everyone with the repository.
    Team,
    /// Only the person of this computer.
    Person,
}

impl MemoryOwner {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Team => "team",
            Self::Person => "person",
        }
    }

    /// Parses a token.
    pub fn parse(raw: &str) -> Result<Self, KnowledgeError> {
        match raw {
            "team" => Ok(Self::Team),
            "person" => Ok(Self::Person),
            _ => Err(KnowledgeError::Unknown(raw.to_owned())),
        }
    }
}
