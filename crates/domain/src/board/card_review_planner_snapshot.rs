//! [`CardReviewPlannerSnapshot`] — review fields for reconciliation.

use super::auto_fix_loop_state::AutoFixLoopState;
use super::card_review_report::CardReviewReport;
use super::review_verdict::ReviewVerdict;

/// Minimal review snapshot consumed by the reconciliation planner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardReviewPlannerSnapshot {
    tests_collected: bool,
    scan_collected: bool,
    reviewed: bool,
    checks_failed: bool,
    open_blockers: u32,
    open_majors: u32,
    auto_fix: AutoFixLoopState,
    review_verdict: ReviewVerdict,
}

impl CardReviewPlannerSnapshot {
    /// Builds a snapshot from a report.
    #[must_use]
    pub fn from_report(report: &CardReviewReport) -> Self {
        Self {
            tests_collected: report.tests_collected(),
            scan_collected: report.scan_collected(),
            reviewed: report.code_review().done(),
            checks_failed: report.checks_failed(),
            open_blockers: report.open_blockers(),
            open_majors: report.open_majors(),
            auto_fix: report.auto_fix().clone(),
            review_verdict: report.verdict(),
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

    /// Whether an agent read the changes.
    #[must_use]
    pub const fn reviewed(&self) -> bool {
        self.reviewed
    }

    /// Whether the tests or the checks found something to fix.
    #[must_use]
    pub const fn checks_failed(&self) -> bool {
        self.checks_failed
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
