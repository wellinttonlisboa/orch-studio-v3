//! [`NeedsYouReason`] — what a card waits a person for.

/// Most pressing thing a person has to do on a card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NeedsYouReason {
    /// Flow approval pending.
    PendingApproval,
    /// The agent asked something it cannot go on without.
    OpenQuestion,
    /// `spec.md` still contains `[NEEDS CLARIFICATION]`.
    UnresolvedClarification,
    /// The last agent run of the stage failed.
    FailedRun,
    /// A human gate waits for a decision.
    HumanGate,
}

impl NeedsYouReason {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PendingApproval => "pending_approval",
            Self::OpenQuestion => "open_question",
            Self::UnresolvedClarification => "unresolved_clarification",
            Self::FailedRun => "failed_run",
            Self::HumanGate => "human_gate",
        }
    }
}
