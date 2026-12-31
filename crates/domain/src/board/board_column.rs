//! [`BoardColumn`] — five Compozy columns. Development stage is never a column.

/// Where a card shows on the board; always computed, never stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoardColumn {
    /// A person has to act: answer, approve, fix a failure, or pass a human gate.
    NeedsYou,
    /// An agent, build, deployment, or retry is running.
    Working,
    /// Parked for a wake, checks, a queue, or work that has not started.
    Waiting,
    /// The agent has settled and the card has its own open pull request.
    InReview,
    /// The workflow finished, including Homolog and Production when they apply.
    Done,
}

impl BoardColumn {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NeedsYou => "needs_you",
            Self::Working => "working",
            Self::Waiting => "waiting",
            Self::InReview => "in_review",
            Self::Done => "done",
        }
    }

    /// All columns in left-to-right board order.
    #[must_use]
    pub const fn all_ordered() -> &'static [Self] {
        &[Self::NeedsYou, Self::Working, Self::Waiting, Self::InReview, Self::Done]
    }
}
