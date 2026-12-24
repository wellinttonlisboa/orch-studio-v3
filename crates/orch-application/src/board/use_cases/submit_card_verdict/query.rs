//! [`SubmitCardVerdictQuery`].

pub struct SubmitCardVerdictQuery {
    pub project_id: String,
    pub card_id: String,
    pub verdict: String,
    pub notes: Option<String>,
}
