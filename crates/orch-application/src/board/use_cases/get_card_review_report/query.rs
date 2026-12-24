//! [`GetCardReviewReportQuery`].

/// Loads the guided review report for a card.
pub struct GetCardReviewReportQuery {
    pub project_id: String,
    pub card_id: String,
}
