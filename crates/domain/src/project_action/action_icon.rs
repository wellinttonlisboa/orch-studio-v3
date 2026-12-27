//! [`ActionIcon`].

use super::ProjectActionError;

/// Pictures that an action may have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum ActionIcon {
    Play,
    Globe,
    Flask,
    Package,
    Terminal,
    Bolt,
}

impl ActionIcon {
    const ALL: [Self; 6] =
        [Self::Play, Self::Globe, Self::Flask, Self::Package, Self::Terminal, Self::Bolt];

    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Play => "play",
            Self::Globe => "globe",
            Self::Flask => "flask",
            Self::Package => "package",
            Self::Terminal => "terminal",
            Self::Bolt => "bolt",
        }
    }

    /// Parses a token.
    pub fn parse(raw: &str) -> Result<Self, ProjectActionError> {
        let own = Self::ALL.into_iter().find(|own| own.as_str() == raw);
        own.ok_or_else(|| ProjectActionError::Unknown(raw.to_owned()))
    }
}
