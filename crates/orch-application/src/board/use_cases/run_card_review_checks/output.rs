//! [`RunCardReviewChecksOutput`].

use orch_domain::CardReviewReport;

/// Updated report after checks complete.
pub struct RunCardReviewChecksOutput {
    pub report: CardReviewReport,
    pub gate4_approved: bool,
    pub has_review_markdown: bool,
}
