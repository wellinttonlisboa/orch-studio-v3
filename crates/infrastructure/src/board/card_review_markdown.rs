//! Renders human-readable `review.md` from a domain report.

use std::fmt::Write as _;

use domain::CardReviewReport;

/// Generates markdown content for the card spec directory.
#[must_use]
pub fn render_review_markdown(report: &CardReviewReport) -> String {
    let mut out = String::from("# Guided review\n\n");
    let _ = writeln!(out, "**Verdict:** {}\n", report.verdict().as_str());
    if !report.code_review().summary().is_empty() {
        let _ = writeln!(out, "{}\n", report.code_review().summary());
    }
    out.push_str("## Findings\n\n");
    if report.findings().is_empty() {
        out.push_str("_No findings._\n\n");
    } else {
        for finding in report.findings() {
            let status = match finding.dismissal() {
                Some(reason) => format!("dismissed: {reason}"),
                None if finding.is_resolved() => "resolved".to_owned(),
                None => "open".to_owned(),
            };
            let place = match (finding.file_path(), finding.line()) {
                (Some(path), Some(line)) => format!(" (`{path}:{line}`)"),
                (Some(path), None) => format!(" (`{path}`)"),
                _ => String::new(),
            };
            let _ = writeln!(
                out,
                "- [{} / {status}] {}{place}",
                finding.severity().as_str(),
                finding.message()
            );
            for more in [finding.explanation(), finding.suggestion()] {
                if !more.is_empty() {
                    let _ = writeln!(out, "  - {more}");
                }
            }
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
