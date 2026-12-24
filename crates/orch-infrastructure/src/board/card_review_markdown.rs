//! Renders human-readable `review.md` from a domain report.

use std::fmt::Write as _;

use orch_domain::CardReviewReport;

/// Generates markdown content for the card spec directory.
#[must_use]
pub fn render_review_markdown(report: &CardReviewReport) -> String {
    let mut out = String::from("# Guided review\n\n");
    let _ = writeln!(out, "**Verdict:** {}\n", report.verdict().as_str());
    out.push_str("## Findings\n\n");
    if report.findings().is_empty() {
        out.push_str("_No findings._\n\n");
    } else {
        for finding in report.findings() {
            let status = if finding.is_resolved() { "resolved" } else { "open" };
            let location = finding.file_path().map_or_else(String::new, |p| format!(" (`{p}`)"));
            let _ = writeln!(
                out,
                "- [{} / {}] {}{}",
                finding.severity().as_str(),
                status,
                finding.message(),
                location
            );
        }
        out.push('\n');
    }
    out.push_str("## Tests by level\n\n");
    for row in report.test_results() {
        let _ = writeln!(
            out,
            "- **{}**: passed {}, failed {}, skipped {}",
            row.level().as_str(),
            row.passed(),
            row.failed(),
            row.skipped()
        );
    }
    out.push('\n');
    out.push_str("## Diffs by layer\n\n");
    for diff in report.file_diffs() {
        let _ = writeln!(
            out,
            "- `{}` [{}] +{} / -{}",
            diff.path(),
            diff.layer().as_str(),
            diff.additions(),
            diff.deletions()
        );
    }
    out
}
