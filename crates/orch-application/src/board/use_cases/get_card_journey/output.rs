use orch_domain::{Card, CardJourneyStep, CardJourneyStepView, HumanGate, NextCardActivity};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetCardJourneyOutput {
    pub card: Card,
    pub steps: Vec<CardJourneyStepView>,
    pub current_step: CardJourneyStep,
    pub pending_gate: Option<HumanGate>,
    pub next_activity: NextCardActivity,
}
