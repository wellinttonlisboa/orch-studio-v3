//! [`NeedsYouReason`] — why a card projects into **Needs you**.

/// Human-action reason forcing **Needs you** column projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NeedsYouReason {
    /// Flow or interactive approval pending.
    PendingApproval,
    /// `spec.md` still contains `[NEEDS CLARIFICATION]`.
    UnresolvedClarification,
    /// Linked agent session exceeded watchdog stall threshold.
    StalledSession,
    /// Explicit human gate on the card.
    HumanGate,
    /// Card status already set to **With you**.
    StatusWithYou,
}

impl NeedsYouReason {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PendingApproval => "pending_approval",
            Self::UnresolvedClarification => "unresolved_clarification",
            Self::StalledSession => "stalled_session",
            Self::HumanGate => "human_gate",
            Self::StatusWithYou => "status_with_you",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "pending_approval" => Some(Self::PendingApproval),
            "unresolved_clarification" => Some(Self::UnresolvedClarification),
            "stalled_session" => Some(Self::StalledSession),
            "human_gate" => Some(Self::HumanGate),
            "status_with_you" => Some(Self::StatusWithYou),
            _ => None,
        }
    }
}
