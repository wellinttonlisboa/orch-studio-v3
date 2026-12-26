#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetCardJourneyQuery {
    pub project_id: String,
    pub card_id: String,
}
