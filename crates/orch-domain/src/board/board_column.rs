//! [`BoardColumn`] — five-column Kanban v2 projection.

use super::card_status::CardStatus;

/// Derived Kanban column for board projection (v2 mental model).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoardColumn {
    /// Agent is actively working the card.
    AgentWorking,
    /// Waiting on human input, approval, or clarification.
    NeedsYou,
    /// Ready for the next automated or queued step.
    ReadyToContinue,
    /// Homologation / release validation.
    InHomologation,
    /// Shipped or completed.
    Delivered,
}

impl BoardColumn {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AgentWorking => "agent",
            Self::NeedsYou => "you",
            Self::ReadyToContinue => "waiting",
            Self::InHomologation => "homolog",
            Self::Delivered => "done",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "agent" | "with_agent" => Some(Self::AgentWorking),
            "you" | "with_you" => Some(Self::NeedsYou),
            "waiting" => Some(Self::ReadyToContinue),
            "homolog" | "staging" => Some(Self::InHomologation),
            "done" => Some(Self::Delivered),
            _ => None,
        }
    }

    /// All columns in left-to-right board order.
    #[must_use]
    pub const fn all_ordered() -> &'static [Self] {
        &[
            Self::AgentWorking,
            Self::NeedsYou,
            Self::ReadyToContinue,
            Self::InHomologation,
            Self::Delivered,
        ]
    }

    /// Maps a persisted [`CardStatus`] to its default column (before live overrides).
    #[must_use]
    pub const fn from_card_status(status: CardStatus) -> Self {
        match status {
            CardStatus::WithAgent => Self::AgentWorking,
            CardStatus::WithYou => Self::NeedsYou,
            CardStatus::Waiting => Self::ReadyToContinue,
            CardStatus::Staging => Self::InHomologation,
            CardStatus::Done => Self::Delivered,
        }
    }
}
