//! List card verification runs query.

pub struct ListCardVerificationRunsQuery {
    pub project_id: String,
    pub card_id: String,
    pub stage: Option<String>,
}
