//! [`CardSituation`].

use orch_domain::{
    BoardColumnProjection, CardArtifactPresence, CardSignals, CardStageView, HumanGate,
    NextCardActivity,
};

/// Everything about a card that is computed instead of stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardSituation {
    /// Documents already written.
    pub artifacts: CardArtifactPresence,
    /// What happens around the card.
    pub signals: CardSignals,
    /// Where the card shows on the board and why.
    pub projection: BoardColumnProjection,
    /// Progress through the stages.
    pub stages: Vec<CardStageView>,
    /// Decision the card waits for.
    pub pending_gate: Option<HumanGate>,
    /// Recommended next step.
    pub next_activity: NextCardActivity,
}
