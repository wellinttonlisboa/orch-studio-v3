//! [`LearnMode`].

use super::KnowledgeError;

/// What happens to what the agents learn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LearnMode {
    /// The agent proposes, and a person keeps.
    #[default]
    Ask,
    /// It is kept for the person without asking, unless it says the opposite of a memory.
    Always,
    /// No agent is asked for it by itself.
    Never,
}

impl LearnMode {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Always => "always",
            Self::Never => "never",
        }
    }

    /// Reads a token.
    pub fn parse(raw: &str) -> Result<Self, KnowledgeError> {
        [Self::Ask, Self::Always, Self::Never]
            .into_iter()
            .find(|own| own.as_str() == raw)
            .ok_or_else(|| KnowledgeError::Unknown(raw.to_owned()))
    }
}
