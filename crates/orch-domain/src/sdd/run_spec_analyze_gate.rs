//! Pure constitution & spec-kit analyze gate.

use super::spec_analyze_finding::{SpecAnalyzeFinding, SpecAnalyzeSeverity};
use super::spec_analyze_report::SpecAnalyzeReport;

const CLARIFICATION_MARKER: &str = "[NEEDS CLARIFICATION]";

/// Counts unresolved `[NEEDS CLARIFICATION]` markers in `spec.md`.
#[must_use]
pub fn count_unresolved_clarifications(spec_md: &str) -> u32 {
    spec_md.match_indices(CLARIFICATION_MARKER).count() as u32
}

fn count_clarifications(spec_md: &str) -> u32 {
    count_unresolved_clarifications(spec_md)
}

fn push_missing(findings: &mut Vec<SpecAnalyzeFinding>, code: &str, present: bool, label: &str) {
    if !present {
        findings.push(SpecAnalyzeFinding {
            severity: SpecAnalyzeSeverity::Error,
            code: code.to_owned(),
            message: format!("Missing required artifact: {label}"),
        });
    }
}

/// Runs the deterministic analyze gate on in-memory artifact bodies.
#[must_use]
pub fn run_spec_analyze_gate(
    spec_md: Option<&str>,
    plan_md: Option<&str>,
    tasks_md: Option<&str>,
    constitution_md: Option<&str>,
) -> SpecAnalyzeReport {
    let mut findings = Vec::new();

    let spec_body = spec_md.unwrap_or("");
    let plan_body = plan_md.unwrap_or("");
    let tasks_body = tasks_md.unwrap_or("");
    let constitution_body = constitution_md.unwrap_or("");

    push_missing(
        &mut findings,
        "missing_spec_md",
        spec_md.is_some_and(|s| !s.trim().is_empty()),
        "spec.md",
    );
    push_missing(
        &mut findings,
        "missing_plan_md",
        plan_md.is_some_and(|s| !s.trim().is_empty()),
        "plan.md",
    );
    push_missing(
        &mut findings,
        "missing_tasks_md",
        tasks_md.is_some_and(|s| !s.trim().is_empty()),
        "tasks.md",
    );

    if constitution_body.trim().is_empty() {
        findings.push(SpecAnalyzeFinding {
            severity: SpecAnalyzeSeverity::Warning,
            code: "missing_constitution".into(),
            message: "No effective constitution document was found".into(),
        });
    }

    let unresolved_clarifications = count_clarifications(spec_body);
    if unresolved_clarifications > 0 {
        findings.push(SpecAnalyzeFinding {
            severity: SpecAnalyzeSeverity::Error,
            code: "unresolved_clarifications".into(),
            message: format!(
                "{unresolved_clarifications} unresolved [NEEDS CLARIFICATION] marker(s) in spec.md"
            ),
        });
    }

    if tasks_body.trim().is_empty() && tasks_md.is_some() {
        findings.push(SpecAnalyzeFinding {
            severity: SpecAnalyzeSeverity::Warning,
            code: "empty_tasks_md".into(),
            message: "tasks.md has no checklist content".into(),
        });
    }

    if plan_body.trim().is_empty() && plan_md.is_some() {
        findings.push(SpecAnalyzeFinding {
            severity: SpecAnalyzeSeverity::Warning,
            code: "empty_plan_md".into(),
            message: "plan.md is empty".into(),
        });
    }

    let passed = !findings.iter().any(|f| f.severity == SpecAnalyzeSeverity::Error);
    SpecAnalyzeReport { passed, findings, unresolved_clarifications }
}
