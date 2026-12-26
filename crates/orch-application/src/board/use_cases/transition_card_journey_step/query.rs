#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionCardJourneyStepQuery {
    pub project_id: String,
    pub card_id: String,
    pub step: String,
    pub reopen: bool,
}
