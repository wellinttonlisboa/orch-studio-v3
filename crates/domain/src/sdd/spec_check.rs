//! [`SpecCheck`].

use crate::board::{CardSize, CardStage};

/// A look at the documents of a card, after the optional commands of `github/spec-kit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpecCheck {
    /// Whether the requirements are complete and clear. A person ticks each one.
    Checklist,
    /// Whether the spec, the plan, and the tasks say the same.
    Analyze,
    /// Whether the code does what the documents say. What is missing becomes a task.
    Converge,
}

impl SpecCheck {
    /// Stage whose work it looks at.
    #[must_use]
    pub const fn stage(self) -> CardStage {
        match self {
            Self::Checklist => CardStage::Plan,
            Self::Analyze => CardStage::Tasks,
            Self::Converge => CardStage::Implement,
        }
    }

    /// Whether a card of this size asks for it. A person can ask for any of them in any card.
    #[must_use]
    pub const fn is_asked_by(self, size: CardSize) -> bool {
        match self {
            Self::Checklist | Self::Analyze => matches!(size, CardSize::Large),
            Self::Converge => !matches!(size, CardSize::Small),
        }
    }

    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Checklist => "checklist",
            Self::Analyze => "analyze",
            Self::Converge => "converge",
        }
    }

    /// Parses a stable API token.
    #[must_use]
    pub fn from_str_token(raw: &str) -> Option<Self> {
        [Self::Checklist, Self::Analyze, Self::Converge].into_iter().find(|own| own.as_str() == raw)
    }
}
