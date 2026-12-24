//! [`RunCardReviewChecksOutput`].

use orch_domain::CardReviewReport;

/// Updated report after checks complete.
pub struct RunCardReviewChecksOutput {
    pub report: CardReviewReport,
}
