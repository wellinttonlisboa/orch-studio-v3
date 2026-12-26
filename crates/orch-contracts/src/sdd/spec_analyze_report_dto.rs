//! Analyze gate report wire type.

use orch_domain::SpecAnalyzeReport;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::spec_analyze_finding_dto::SpecAnalyzeFindingDto;

/// Constitution / spec-kit analyze gate output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SpecAnalyzeReportDto {
    /// Gate pass flag.
    pub passed: bool,
    /// Findings list.
    pub findings: Vec<SpecAnalyzeFindingDto>,
    /// Unresolved clarification marker count.
    pub unresolved_clarifications: u32,
}

impl From<SpecAnalyzeReport> for SpecAnalyzeReportDto {
    fn from(value: SpecAnalyzeReport) -> Self {
        Self {
            passed: value.passed,
            findings: value.findings.into_iter().map(Into::into).collect(),
            unresolved_clarifications: value.unresolved_clarifications,
        }
    }
}
