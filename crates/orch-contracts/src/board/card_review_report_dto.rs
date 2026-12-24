//! Guided review report wire format.

use orch_domain::CardReviewReport;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct CardReviewReportDto {
    pub verdict: String,
    pub verdict_notes: String,
    pub findings: Vec<ReviewFindingDto>,
    pub test_results: Vec<TestLevelResultDto>,
    pub traceability: Vec<TraceabilityRowDto>,
    pub file_diffs: Vec<FileLayerDiffDto>,
    pub auto_fix: AutoFixLoopDto,
    pub tests_collected: bool,
    pub scan_collected: bool,
    pub gate4_approved: bool,
    pub has_review_markdown: bool,
    pub test_pass_rate: f32,
    pub open_blockers: u32,
    pub open_majors: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ReviewFindingDto {
    pub id: String,
    pub severity: String,
    pub message: String,
    pub file_path: Option<String>,
    pub line: Option<u32>,
    pub resolved: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TestLevelResultDto {
    pub level: String,
    pub passed: u32,
    pub failed: u32,
    pub skipped: u32,
    pub output_excerpt: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TraceabilityRowDto {
    pub criterion_id: String,
    pub test_case_id: Option<String>,
    pub task_id: Option<String>,
    pub finding_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct FileLayerDiffDto {
    pub path: String,
    pub layer: String,
    pub additions: u32,
    pub deletions: u32,
    pub diff_excerpt: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AutoFixLoopDto {
    pub iteration: u32,
    pub max_iterations: u32,
    pub last_trigger_reason: Option<String>,
}

pub struct CardReviewReportParts {
    pub report: CardReviewReport,
    pub has_review_markdown: bool,
    pub gate4_approved: bool,
}

impl From<CardReviewReportParts> for CardReviewReportDto {
    fn from(parts: CardReviewReportParts) -> Self {
        let report = parts.report;
        Self {
            verdict: report.verdict().as_str().to_owned(),
            verdict_notes: report.verdict_notes().to_owned(),
            findings: report
                .findings()
                .iter()
                .map(|f| ReviewFindingDto {
                    id: f.id().to_owned(),
                    severity: f.severity().as_str().to_owned(),
                    message: f.message().to_owned(),
                    file_path: f.file_path().map(str::to_owned),
                    line: f.line(),
                    resolved: f.is_resolved(),
                })
                .collect(),
            test_results: report
                .test_results()
                .iter()
                .map(|r| TestLevelResultDto {
                    level: r.level().as_str().to_owned(),
                    passed: r.passed(),
                    failed: r.failed(),
                    skipped: r.skipped(),
                    output_excerpt: r.output_excerpt().to_owned(),
                })
                .collect(),
            traceability: report
                .traceability()
                .iter()
                .map(|row| TraceabilityRowDto {
                    criterion_id: row.criterion_id().to_owned(),
                    test_case_id: row.test_case_id().map(str::to_owned),
                    task_id: row.task_id().map(str::to_owned),
                    finding_id: row.finding_id().map(str::to_owned),
                })
                .collect(),
            file_diffs: report
                .file_diffs()
                .iter()
                .map(|d| FileLayerDiffDto {
                    path: d.path().to_owned(),
                    layer: d.layer().as_str().to_owned(),
                    additions: d.additions(),
                    deletions: d.deletions(),
                    diff_excerpt: d.diff_excerpt().to_owned(),
                })
                .collect(),
            auto_fix: AutoFixLoopDto {
                iteration: report.auto_fix().iteration(),
                max_iterations: report.auto_fix().max_iterations(),
                last_trigger_reason: report.auto_fix().last_trigger_reason().map(str::to_owned),
            },
            tests_collected: report.tests_collected(),
            scan_collected: report.scan_collected(),
            gate4_approved: parts.gate4_approved,
            has_review_markdown: parts.has_review_markdown,
            test_pass_rate: report.test_pass_rate(),
            open_blockers: report.open_blockers(),
            open_majors: report.open_majors(),
        }
    }
}
