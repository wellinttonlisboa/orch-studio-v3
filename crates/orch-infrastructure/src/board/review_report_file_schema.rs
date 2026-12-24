//! Persistence schema for [`CardReviewReport`].

use orch_domain::{
    ArchitecturalLayer, AutoFixLoopState, CardReviewReport, FileLayerDiffSummary, ReviewFinding,
    ReviewFindingSeverity, ReviewVerdict, TestLevel, TestLevelResult, TraceabilityRow,
};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct StoredReviewReport {
    verdict: String,
    verdict_notes: String,
    findings: Vec<StoredFinding>,
    test_results: Vec<StoredTestLevelResult>,
    traceability: Vec<StoredTraceabilityRow>,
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
    resolved: bool,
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
struct StoredTraceabilityRow {
    criterion_id: String,
    #[serde(rename = "test_case_id")]
    test_case_ref: Option<String>,
    #[serde(rename = "task_id")]
    task_ref: Option<String>,
    #[serde(rename = "finding_id")]
    finding_ref: Option<String>,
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
            traceability: report
                .traceability()
                .iter()
                .map(StoredTraceabilityRow::from_domain)
                .collect(),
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
        let traceability: Vec<_> =
            self.traceability.into_iter().map(StoredTraceabilityRow::into_domain).collect();
        let file_diffs: Result<Vec<_>, _> =
            self.file_diffs.into_iter().map(StoredFileDiff::into_domain).collect();
        Ok(CardReviewReport::empty()
            .apply_verdict(verdict, self.verdict_notes)
            .with_findings(findings?)
            .with_test_results(test_results?)
            .with_traceability(traceability)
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
            resolved: finding.is_resolved(),
        }
    }

    fn into_domain(self) -> Result<ReviewFinding, String> {
        let severity = ReviewFindingSeverity::from_str_token(&self.severity)
            .ok_or_else(|| format!("invalid severity {}", self.severity))?;
        let mut finding = ReviewFinding::new(self.id, severity, self.message);
        if let Some(path) = self.file_path {
            finding = finding.with_location(path, self.line);
        }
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

impl StoredTraceabilityRow {
    fn from_domain(row: &TraceabilityRow) -> Self {
        Self {
            criterion_id: row.criterion_id().to_owned(),
            test_case_ref: row.test_case_id().map(str::to_owned),
            task_ref: row.task_id().map(str::to_owned),
            finding_ref: row.finding_id().map(str::to_owned),
        }
    }

    fn into_domain(self) -> TraceabilityRow {
        let mut row = TraceabilityRow::new(self.criterion_id);
        if let Some(tc) = self.test_case_ref {
            row = row.with_test_case(tc);
        }
        if let Some(task) = self.task_ref {
            row = row.with_task(task);
        }
        if let Some(finding) = self.finding_ref {
            row = row.with_finding(finding);
        }
        row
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
