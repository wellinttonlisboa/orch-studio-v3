//! [`MemoryKind`].

use super::KnowledgeError;

/// What kind of thing a memory says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryKind {
    /// Something that was decided.
    Decision,
    /// How something is done here.
    HowTo,
    /// Something that goes wrong.
    Caution,
    /// How things are.
    Fact,
}

impl MemoryKind {
    const ALL: [Self; 4] = [Self::Decision, Self::HowTo, Self::Caution, Self::Fact];

    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Decision => "decision",
            Self::HowTo => "how_to",
            Self::Caution => "caution",
            Self::Fact => "fact",
        }
    }

    /// Parses a token.
    pub fn parse(raw: &str) -> Result<Self, KnowledgeError> {
        let own = Self::ALL.into_iter().find(|own| own.as_str() == raw);
        own.ok_or_else(|| KnowledgeError::Unknown(raw.to_owned()))
    }
}
