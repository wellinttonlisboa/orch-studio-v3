//! [`GetBoardProjectionOutput`].

use orch_domain::{BoardColumn, BoardColumnProjection, Card, CardJourneyStepView, NeedsYouReason};

/// One projected card on the board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardProjectionCard {
    /// Underlying card aggregate.
    pub card: Card,
    /// Derived column projection.
    pub projection: BoardColumnProjection,
    /// Nine-step journey snapshot.
    pub journey_steps: Vec<CardJourneyStepView>,
    /// Pending flow approvals on this card.
    pub pending_approval_count: u32,
    /// Linked agent profile slug when set.
    pub agent_profile_slug: Option<String>,
    /// Resolved label tokens for chips.
    pub label_tokens: Vec<(String, String, String)>,
}

/// Board projection payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetBoardProjectionOutput {
    /// Project id wire token.
    pub project_id: String,
    /// Projected cards after filters.
    pub cards: Vec<BoardProjectionCard>,
    /// WIP count in **Agents working**.
    pub agent_working_count: u32,
    /// WIP limit for agent column.
    pub agent_working_limit: u32,
    /// Per-column counts keyed by [`BoardColumn`] token.
    pub column_counts: Vec<(BoardColumn, u32)>,
    /// Count in **Needs you**.
    pub needs_you_count: u32,
}

impl BoardProjectionCard {
    /// Needs-you reason token when present.
    #[must_use]
    pub fn needs_you_reason_token(&self) -> Option<&'static str> {
        self.projection.needs_you_reason.map(NeedsYouReason::as_str)
    }
}
