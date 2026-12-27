//! [`ActionOwner`].

use super::ProjectActionError;

/// Who has an action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionOwner {
    /// Everyone with the repository.
    Team,
    /// Only the person of this computer.
    Person,
}

impl ActionOwner {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Team => "team",
            Self::Person => "person",
        }
    }

    /// Parses a token.
    pub fn parse(raw: &str) -> Result<Self, ProjectActionError> {
        match raw {
            "team" => Ok(Self::Team),
            "person" => Ok(Self::Person),
            _ => Err(ProjectActionError::Unknown(raw.to_owned())),
        }
    }
}
