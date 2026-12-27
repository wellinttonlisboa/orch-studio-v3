//! [`CardReviewReport`] — guided review aggregate.

use super::auto_fix_loop_state::AutoFixLoopState;
use super::file_layer_diff_summary::FileLayerDiffSummary;
use super::review_finding::ReviewFinding;
use super::review_finding_severity::ReviewFindingSeverity;
use super::review_verdict::ReviewVerdict;
use super::test_level::TestLevel;
use super::test_level_result::TestLevelResult;
use super::traceability_row::TraceabilityRow;

/// Structured guided review state for a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardReviewReport {
    verdict: ReviewVerdict,
    verdict_notes: String,
    findings: Vec<ReviewFinding>,
    test_results: Vec<TestLevelResult>,
    traceability: Vec<TraceabilityRow>,
    file_diffs: Vec<FileLayerDiffSummary>,
    auto_fix: AutoFixLoopState,
    tests_collected: bool,
    scan_collected: bool,
}

impl CardReviewReport {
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
            traceability: Vec::new(),
            file_diffs: Vec::new(),
            auto_fix: AutoFixLoopState::new(),
            tests_collected: false,
            scan_collected: false,
        }
    }

    /// Current Gate 4 verdict state.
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

    /// CRITERION → TC → TASK → FINDING matrix rows.
    #[must_use]
    pub fn traceability(&self) -> &[TraceabilityRow] {
        &self.traceability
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

    /// Whether Gate 4 may be approved.
    #[must_use]
    pub fn gate4_ready(&self) -> bool {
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

    /// Replaces traceability rows and returns `self`.
    #[must_use]
    pub fn with_traceability(mut self, traceability: Vec<TraceabilityRow>) -> Self {
        self.traceability = traceability;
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
