use orch_domain::{Card, CardStage};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionCardStageOutput {
    /// The card in its new stage.
    pub card: Card,
    /// Stage the card left.
    pub from: CardStage,
}
