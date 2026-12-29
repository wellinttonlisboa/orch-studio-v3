//! [`CardReviewReport`] — guided review aggregate.

use super::auto_fix_loop_state::AutoFixLoopState;
use super::code_review::CodeReview;
use super::file_layer_diff_summary::FileLayerDiffSummary;
use super::review_finding::ReviewFinding;
use super::review_finding_severity::ReviewFindingSeverity;
use super::review_verdict::ReviewVerdict;
use super::test_level::TestLevel;
use super::test_level_result::TestLevelResult;

/// Structured guided review state for a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardReviewReport {
    verdict: ReviewVerdict,
    verdict_notes: String,
    findings: Vec<ReviewFinding>,
    test_results: Vec<TestLevelResult>,
    code_review: CodeReview,
    file_diffs: Vec<FileLayerDiffSummary>,
    auto_fix: AutoFixLoopState,
    tests_collected: bool,
    scan_collected: bool,
}

impl CardReviewReport {
    /// Beginning of the ids of what the code review found.
    pub const CODE_REVIEW: &'static str = "review-";

    /// Empty report before any checks run.
    #[must_use]
    pub fn empty() -> Self {
        let test_results =
            TestLevel::all_ordered().iter().copied().map(TestLevelResult::empty).collect();
        Self {
            verdict: ReviewVerdict::Pending,
            verdict_notes: String::new(),
            findings: Vec::new(),
            test_results,
            code_review: CodeReview::default(),
            file_diffs: Vec::new(),
            auto_fix: AutoFixLoopState::new(),
            tests_collected: false,
            scan_collected: false,
        }
    }

    /// The verdict now.
    #[must_use]
    pub const fn verdict(&self) -> ReviewVerdict {
        self.verdict
    }

    /// Human notes attached to the verdict.
    #[must_use]
    pub fn verdict_notes(&self) -> &str {
        &self.verdict_notes
    }

    /// Structured findings from tests and scans.
    #[must_use]
    pub fn findings(&self) -> &[ReviewFinding] {
        &self.findings
    }

    /// Aggregated test results by level.
    #[must_use]
    pub fn test_results(&self) -> &[TestLevelResult] {
        &self.test_results
    }

    /// What an agent said after reading the changes.
    #[must_use]
    pub const fn code_review(&self) -> &CodeReview {
        &self.code_review
    }

    /// Per-file diff summaries grouped by layer.
    #[must_use]
    pub fn file_diffs(&self) -> &[FileLayerDiffSummary] {
        &self.file_diffs
    }

    /// Auto-fix loop state.
    #[must_use]
    pub fn auto_fix(&self) -> &AutoFixLoopState {
        &self.auto_fix
    }

    /// Whether `TEST_RUN` evidence was collected.
    #[must_use]
    pub const fn tests_collected(&self) -> bool {
        self.tests_collected
    }

    /// Whether `CODE_SCAN` evidence was collected.
    #[must_use]
    pub const fn scan_collected(&self) -> bool {
        self.scan_collected
    }

    /// Count of unresolved findings for a severity.
    #[must_use]
    pub fn open_count(&self, severity: ReviewFindingSeverity) -> u32 {
        self.findings.iter().filter(|f| !f.is_resolved() && f.severity() == severity).count() as u32
    }

    /// Whether the tests or the checks, and not the reading of the changes, hold the verdict.
    #[must_use]
    pub fn checks_failed(&self) -> bool {
        let own = |found: &&ReviewFinding| !found.id().starts_with(Self::CODE_REVIEW);
        self.findings.iter().filter(own).any(ReviewFinding::blocks_verdict)
    }

    /// Unresolved blocker count.
    #[must_use]
    pub fn open_blockers(&self) -> u32 {
        self.open_count(ReviewFindingSeverity::Blocker)
    }

    /// Unresolved major count.
    #[must_use]
    pub fn open_majors(&self) -> u32 {
        self.open_count(ReviewFindingSeverity::Major)
    }

    /// Pass rate across all tiers (0.0–1.0); 1.0 when no tests ran.
    #[must_use]
    pub fn test_pass_rate(&self) -> f32 {
        let mut passed = 0u32;
        let mut total = 0u32;
        for row in &self.test_results {
            passed = passed.saturating_add(row.passed());
            total = total.saturating_add(row.total());
        }
        if total == 0 {
            1.0
        } else {
            let ratio = f64::from(passed) / f64::from(total);
            ratio as f32
        }
    }

    /// Whether the verdict may approve it.
    #[must_use]
    pub fn ready_for_verdict(&self) -> bool {
        self.tests_collected
            && self.scan_collected
            && self.open_blockers() == 0
            && self.open_majors() == 0
    }

    /// Replaces findings and returns `self`.
    #[must_use]
    pub fn with_findings(mut self, findings: Vec<ReviewFinding>) -> Self {
        self.findings = findings;
        self
    }

    /// Replaces test results and returns `self`.
    #[must_use]
    pub fn with_test_results(mut self, test_results: Vec<TestLevelResult>) -> Self {
        self.test_results = test_results;
        self
    }

    /// Replaces the review of the agent, without touching the findings, and returns `self`.
    #[must_use]
    pub fn with_code_review(mut self, code_review: CodeReview) -> Self {
        self.code_review = code_review;
        self
    }

    /// Takes the findings of a new code review in the place of the ones of the last. What a person
    /// left out stays out when the agent tells it again.
    #[must_use]
    pub fn reviewed(mut self, summary: impl Into<String>, findings: Vec<ReviewFinding>) -> Self {
        let (before, mut kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.findings)
            .into_iter()
            .partition(|own| own.id().starts_with(Self::CODE_REVIEW));
        kept.extend(findings.into_iter().map(|own| {
            let known = before.iter().find(|known| known.is_same_as(&own));
            let reason = known.and_then(ReviewFinding::dismissal).map(str::to_owned);
            own.with_dismissal(reason)
        }));
        self.findings = kept;
        self.code_review = CodeReview::new(true, summary);
        self
    }

    /// The code is about to change: tests, checks, and the code review have to run again. The
    /// findings stay until then, so that the agent knows what to fix.
    #[must_use]
    pub fn outdated(mut self) -> Self {
        self.tests_collected = false;
        self.scan_collected = false;
        self.code_review = CodeReview::default();
        self
    }

    /// Replaces file diff summaries and returns `self`.
    #[must_use]
    pub fn with_file_diffs(mut self, file_diffs: Vec<FileLayerDiffSummary>) -> Self {
        self.file_diffs = file_diffs;
        self
    }

    /// Updates the tests-collected flag and returns `self`.
    #[must_use]
    pub const fn with_tests_collected(mut self, collected: bool) -> Self {
        self.tests_collected = collected;
        self
    }

    /// Updates the scan-collected flag and returns `self`.
    #[must_use]
    pub const fn with_scan_collected(mut self, collected: bool) -> Self {
        self.scan_collected = collected;
        self
    }

    /// Replaces auto-fix state and returns `self`.
    #[must_use]
    pub fn with_auto_fix(mut self, auto_fix: AutoFixLoopState) -> Self {
        self.auto_fix = auto_fix;
        self
    }

    /// Sets verdict and notes and returns `self`.
    #[must_use]
    pub fn apply_verdict(mut self, verdict: ReviewVerdict, notes: impl Into<String>) -> Self {
        self.verdict = verdict;
        self.verdict_notes = notes.into();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{CardReviewReport, ReviewFinding, ReviewFindingSeverity};

    fn finding(id: &str, words: &str) -> ReviewFinding {
        ReviewFinding::new(id, ReviewFindingSeverity::Major, words).with_location("a.ts", Some(3))
    }

    #[test]
    fn a_new_code_review_replaces_the_last_one_and_keeps_what_was_left_out() {
        let left_out = finding("review-1", "Long name").with_dismissal(Some("API".to_owned()));
        let report = CardReviewReport::empty().with_findings(vec![
            finding("test-unit", "failed"),
            left_out,
            finding("review-2", "No limit"),
        ]);
        assert_eq!(report.open_majors(), 2);
        let report = report.reviewed("Better", vec![finding("review-1", " long NAME ")]);
        let ids: Vec<_> = report.findings().iter().map(ReviewFinding::id).collect();
        assert_eq!(ids, ["test-unit", "review-1"]);
        assert_eq!(report.findings()[1].dismissal(), Some("API"));
        assert_eq!(report.open_majors(), 1);
        assert!(report.code_review().done());
    }

    #[test]
    fn code_that_changes_needs_its_evidence_again() {
        let report = CardReviewReport::empty()
            .with_tests_collected(true)
            .with_scan_collected(true)
            .reviewed("Fine", vec![finding("review-1", "No limit")])
            .outdated();
        assert!(!report.tests_collected() && !report.scan_collected());
        assert!(!report.code_review().done());
        assert_eq!(report.open_majors(), 1, "what to fix");
    }
}
