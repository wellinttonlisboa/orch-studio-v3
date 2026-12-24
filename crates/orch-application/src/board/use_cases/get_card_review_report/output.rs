//! [`GetCardReviewReportOutput`].

use orch_domain::CardReviewReport;

/// Structured guided review overview for adapters.
pub struct GetCardReviewReportOutput {
    pub report: CardReviewReport,
    pub has_review_markdown: bool,
    pub gate4_approved: bool,
}
