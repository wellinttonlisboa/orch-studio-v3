//! [`KnowledgeSource`].

use super::KnowledgeError;

/// Where something that is known about a project is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KnowledgeSource {
    /// A memory.
    Memory,
    /// An architecture decision.
    Decision,
    /// A document of the project.
    Document,
    /// A card that was delivered.
    Card,
}

impl KnowledgeSource {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Memory => "memory",
            Self::Decision => "decision",
            Self::Document => "document",
            Self::Card => "card",
        }
    }

    /// Parses a token.
    pub fn parse(raw: &str) -> Result<Self, KnowledgeError> {
        let own = [Self::Memory, Self::Decision, Self::Document, Self::Card].into_iter();
        let mut own = own.filter(|own| own.as_str() == raw);
        own.next().ok_or_else(|| KnowledgeError::Unknown(raw.to_owned()))
    }
}
