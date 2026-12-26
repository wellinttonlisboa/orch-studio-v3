#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionCardStageQuery {
    pub project_id: String,
    pub card_id: String,
    pub stage: String,
}
