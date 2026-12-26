//! [`SpecAnalyzeReport`] — constitution & spec-kit gate output.

use super::spec_analyze_finding::SpecAnalyzeFinding;

/// Result of running the constitution analyze gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecAnalyzeReport {
    /// Whether the gate passed (no error-level findings).
    pub passed: bool,
    /// Structured findings.
    pub findings: Vec<SpecAnalyzeFinding>,
    /// Count of `[NEEDS CLARIFICATION]` markers still open in `spec.md`.
    pub unresolved_clarifications: u32,
}
