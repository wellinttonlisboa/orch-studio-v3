//! [`BoardColumn`] — five-column Kanban v2 projection.

/// Where a card shows on the board; always computed, never stored.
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
}
