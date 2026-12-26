use orch_domain::{BoardColumnProjection, Card, CardStageView, HumanGate, NextCardActivity};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetCardJourneyOutput {
    pub card: Card,
    pub projection: BoardColumnProjection,
    pub stages: Vec<CardStageView>,
    pub pending_gate: Option<HumanGate>,
    pub next_activity: NextCardActivity,
}
