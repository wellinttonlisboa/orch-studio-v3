//! Persistence schema for [`CardReviewReport`].

use domain::{
    ArchitecturalLayer, AutoFixLoopState, CardReviewReport, CodeReview, FileLayerDiffSummary,
    ReviewFinding, ReviewFindingSeverity, ReviewVerdict, TestLevel, TestLevelResult,
};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct StoredReviewReport {
    verdict: String,
    verdict_notes: String,
    findings: Vec<StoredFinding>,
    test_results: Vec<StoredTestLevelResult>,
    #[serde(default)]
    code_review: Option<StoredCodeReview>,
    file_diffs: Vec<StoredFileDiff>,
    auto_fix: StoredAutoFixLoop,
    tests_collected: bool,
    scan_collected: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct StoredFinding {
    id: String,
    severity: String,
    message: String,
    file_path: Option<String>,
    line: Option<u32>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    explanation: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    suggestion: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    reference: String,
    resolved: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dismissal: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct StoredCodeReview {
    done: bool,
    summary: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct StoredTestLevelResult {
    level: String,
    passed: u32,
    failed: u32,
    skipped: u32,
    output_excerpt: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct StoredFileDiff {
    path: String,
    layer: String,
    additions: u32,
    deletions: u32,
    diff_excerpt: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct StoredAutoFixLoop {
    iteration: u32,
    max_iterations: u32,
    last_trigger_reason: Option<String>,
}

impl StoredReviewReport {
    pub fn from_domain(report: &CardReviewReport) -> Self {
        Self {
            verdict: report.verdict().as_str().to_owned(),
            verdict_notes: report.verdict_notes().to_owned(),
            findings: report.findings().iter().map(StoredFinding::from_domain).collect(),
            test_results: report
                .test_results()
                .iter()
                .map(StoredTestLevelResult::from_domain)
                .collect(),
            code_review: Some(StoredCodeReview {
                done: report.code_review().done(),
                summary: report.code_review().summary().to_owned(),
            }),
            file_diffs: report.file_diffs().iter().map(StoredFileDiff::from_domain).collect(),
            auto_fix: StoredAutoFixLoop::from_domain(report.auto_fix()),
            tests_collected: report.tests_collected(),
            scan_collected: report.scan_collected(),
        }
    }

    pub fn into_domain(self) -> Result<CardReviewReport, String> {
        let verdict = ReviewVerdict::from_str_token(&self.verdict)
            .ok_or_else(|| format!("invalid verdict {}", self.verdict))?;
        let findings: Result<Vec<_>, _> =
            self.findings.into_iter().map(StoredFinding::into_domain).collect();
        let test_results: Result<Vec<_>, _> =
            self.test_results.into_iter().map(StoredTestLevelResult::into_domain).collect();
        let file_diffs: Result<Vec<_>, _> =
            self.file_diffs.into_iter().map(StoredFileDiff::into_domain).collect();
        Ok(CardReviewReport::empty()
            .apply_verdict(verdict, self.verdict_notes)
            .with_findings(findings?)
            .with_test_results(test_results?)
            .with_code_review(
                self.code_review
                    .map_or_else(CodeReview::default, |own| CodeReview::new(own.done, own.summary)),
            )
            .with_file_diffs(file_diffs?)
            .with_auto_fix(self.auto_fix.into_domain())
            .with_tests_collected(self.tests_collected)
            .with_scan_collected(self.scan_collected))
    }
}

impl StoredFinding {
    fn from_domain(finding: &ReviewFinding) -> Self {
        Self {
            id: finding.id().to_owned(),
            severity: finding.severity().as_str().to_owned(),
            message: finding.message().to_owned(),
            file_path: finding.file_path().map(str::to_owned),
            line: finding.line(),
            explanation: finding.explanation().to_owned(),
            suggestion: finding.suggestion().to_owned(),
            reference: finding.reference().to_owned(),
            resolved: finding.is_resolved() && finding.dismissal().is_none(),
            dismissal: finding.dismissal().map(str::to_owned),
        }
    }

    fn into_domain(self) -> Result<ReviewFinding, String> {
        let severity = ReviewFindingSeverity::from_str_token(&self.severity)
            .ok_or_else(|| format!("invalid severity {}", self.severity))?;
        let mut finding = ReviewFinding::new(self.id, severity, self.message);
        if let Some(path) = self.file_path {
            finding = finding.with_location(path, self.line);
        }
        finding = finding
            .explained(self.explanation, self.suggestion, self.reference)
            .with_dismissal(self.dismissal);
        if self.resolved {
            finding = finding.mark_resolved();
        }
        Ok(finding)
    }
}

impl StoredTestLevelResult {
    fn from_domain(row: &TestLevelResult) -> Self {
        Self {
            level: row.level().as_str().to_owned(),
            passed: row.passed(),
            failed: row.failed(),
            skipped: row.skipped(),
            output_excerpt: row.output_excerpt().to_owned(),
        }
    }

    fn into_domain(self) -> Result<TestLevelResult, String> {
        let level = TestLevel::from_str_token(&self.level)
            .ok_or_else(|| format!("invalid test level {}", self.level))?;
        Ok(TestLevelResult::new(level, self.passed, self.failed, self.skipped, self.output_excerpt))
    }
}

impl StoredFileDiff {
    fn from_domain(diff: &FileLayerDiffSummary) -> Self {
        Self {
            path: diff.path().to_owned(),
            layer: diff.layer().as_str().to_owned(),
            additions: diff.additions(),
            deletions: diff.deletions(),
            diff_excerpt: diff.diff_excerpt().to_owned(),
        }
    }

    fn into_domain(self) -> Result<FileLayerDiffSummary, String> {
        let layer = ArchitecturalLayer::from_str_token(&self.layer)
            .ok_or_else(|| format!("invalid layer {}", self.layer))?;
        Ok(FileLayerDiffSummary::new(
            self.path,
            layer,
            self.additions,
            self.deletions,
            self.diff_excerpt,
        ))
    }
}

impl StoredAutoFixLoop {
    fn from_domain(state: &AutoFixLoopState) -> Self {
        Self {
            iteration: state.iteration(),
            max_iterations: state.max_iterations(),
            last_trigger_reason: state.last_trigger_reason().map(str::to_owned),
        }
    }

    fn into_domain(self) -> AutoFixLoopState {
        let mut state = AutoFixLoopState::new().with_max_iterations(self.max_iterations);
        for _ in 0..self.iteration {
            let reason = self.last_trigger_reason.clone().unwrap_or_else(|| "auto-fix".to_owned());
            state = state.record_iteration(reason);
        }
        state
    }
}
