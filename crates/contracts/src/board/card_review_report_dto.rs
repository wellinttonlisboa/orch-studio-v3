//! Guided review report wire format.

use domain::CardReviewReport;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct CardReviewReportDto {
    pub verdict: String,
    pub verdict_notes: String,
    pub findings: Vec<ReviewFindingDto>,
    pub test_results: Vec<TestLevelResultDto>,
    /// Whether an agent told what it found in the changes.
    pub code_reviewed: bool,
    /// What it concluded or, when it did not tell its findings as asked, what it said.
    pub code_review_summary: String,
    pub file_diffs: Vec<FileLayerDiffDto>,
    pub auto_fix: AutoFixLoopDto,
    pub tests_collected: bool,
    pub scan_collected: bool,
    pub verdict_approved: bool,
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
    /// Why it matters.
    pub explanation: String,
    /// How to fix it.
    pub suggestion: String,
    /// Requirement or area it is about.
    pub reference: String,
    pub resolved: bool,
    /// Why a person left it out.
    pub dismissal: Option<String>,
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
    pub verdict_approved: bool,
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
                    explanation: f.explanation().to_owned(),
                    suggestion: f.suggestion().to_owned(),
                    reference: f.reference().to_owned(),
                    resolved: f.is_resolved(),
                    dismissal: f.dismissal().map(str::to_owned),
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
            code_reviewed: report.code_review().done(),
            code_review_summary: report.code_review().summary().to_owned(),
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
            verdict_approved: parts.verdict_approved,
            has_review_markdown: parts.has_review_markdown,
            test_pass_rate: report.test_pass_rate(),
            open_blockers: report.open_blockers(),
            open_majors: report.open_majors(),
        }
    }
}

/// Findings for an agent to fix.
#[derive(Debug, Clone, Default, Deserialize, Type)]
pub struct FixReviewFindingsBody {
    /// The ones a person picked. Empty for every one that blocks the verdict.
    #[serde(default)]
    pub finding_ids: Vec<String>,
}

/// Leaves a finding out of the verdict, or brings it back.
#[derive(Debug, Clone, Deserialize, Type)]
pub struct DismissReviewFindingBody {
    /// Why. None brings it back.
    pub reason: Option<String>,
}
