//! [`RunCardReviewChecksQuery`].

/// Triggers test and scan collection for guided review.
pub struct RunCardReviewChecksQuery {
    pub project_id: String,
    pub card_id: String,
}
