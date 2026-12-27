//! [`CardReviewPlannerSnapshot`] — review fields for reconciliation.

use super::auto_fix_loop_state::AutoFixLoopState;
use super::card_review_report::CardReviewReport;
use super::review_verdict::ReviewVerdict;

/// Minimal review snapshot consumed by the reconciliation planner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardReviewPlannerSnapshot {
    tests_collected: bool,
    scan_collected: bool,
    review_md: bool,
    open_blockers: u32,
    open_majors: u32,
    auto_fix: AutoFixLoopState,
    review_verdict: ReviewVerdict,
}

impl CardReviewPlannerSnapshot {
    /// Builds a snapshot from a report and `review.md` presence.
    #[must_use]
    pub fn from_report(report: &CardReviewReport, review_md: bool) -> Self {
        Self {
            tests_collected: report.tests_collected(),
            scan_collected: report.scan_collected(),
            review_md,
            open_blockers: report.open_blockers(),
            open_majors: report.open_majors(),
            auto_fix: report.auto_fix().clone(),
            review_verdict: report.verdict(),
        }
    }

    /// Default when no report has been persisted yet.
    #[must_use]
    pub fn default_missing(review_md: bool) -> Self {
        Self {
            tests_collected: false,
            scan_collected: false,
            review_md,
            open_blockers: 0,
            open_majors: 0,
            auto_fix: AutoFixLoopState::new(),
            review_verdict: ReviewVerdict::Pending,
        }
    }

    /// Whether tests were collected for planner input.
    #[must_use]
    pub const fn tests_collected(&self) -> bool {
        self.tests_collected
    }

    /// Whether scans were collected for planner input.
    #[must_use]
    pub const fn scan_collected(&self) -> bool {
        self.scan_collected
    }

    /// Whether `review.md` exists for planner input.
    #[must_use]
    pub const fn review_md(&self) -> bool {
        self.review_md
    }

    /// Open blocker findings count.
    #[must_use]
    pub const fn open_blockers(&self) -> u32 {
        self.open_blockers
    }

    /// Open major findings count.
    #[must_use]
    pub const fn open_majors(&self) -> u32 {
        self.open_majors
    }

    /// Auto-fix loop snapshot.
    #[must_use]
    pub fn auto_fix(&self) -> &AutoFixLoopState {
        &self.auto_fix
    }

    /// Reported review verdict for planner input.
    #[must_use]
    pub const fn review_verdict(&self) -> ReviewVerdict {
        self.review_verdict
    }
}
