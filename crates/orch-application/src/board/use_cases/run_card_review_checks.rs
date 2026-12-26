//! Run guided review checks use case.

use crate::board::ports::{
    BoardRepository, CardReviewChecksRunner, CardReviewGitDiff, CardReviewReportStore,
};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::WorktreeMetadataRepository;
use orch_domain::{
    CardId, CardReviewReport, HumanGate, ProjectId, ReviewFinding, ReviewFindingSeverity,
    TestLevel, TestLevelResult, TraceabilityRow,
};

/// Triggers test and scan collection for guided review.
pub struct RunCardReviewChecksQuery {
    pub project_id: String,
    pub card_id: String,
}

/// Updated report after checks complete.
pub struct RunCardReviewChecksOutput {
    pub report: CardReviewReport,
    pub gate4_approved: bool,
    pub has_review_markdown: bool,
}

/// Runs `TEST_RUN` and `CODE_SCAN` and refreshes the review report.
pub struct RunCardReviewChecksHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    worktrees: &'a dyn WorktreeMetadataRepository,
    checks: &'a dyn CardReviewChecksRunner,
    diffs: &'a dyn CardReviewGitDiff,
    reports: &'a dyn CardReviewReportStore,
}

impl<'a> RunCardReviewChecksHandler<'a> {
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        worktrees: &'a dyn WorktreeMetadataRepository,
        checks: &'a dyn CardReviewChecksRunner,
        diffs: &'a dyn CardReviewGitDiff,
        reports: &'a dyn CardReviewReportStore,
    ) -> Self {
        Self { projects, boards, worktrees, checks, diffs, reports }
    }

    pub async fn handle(
        &self,
        query: RunCardReviewChecksQuery,
    ) -> Result<RunCardReviewChecksOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        let board = self.boards.load(&project_id).await?;
        let card = board
            .card(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let working_directory = resolve_working_directory(
            self.worktrees,
            &project_id,
            &card_id,
            project.path().as_str(),
        )
        .await?;

        let mut report = self.reports.load(&project_id, card).await?;

        let test_results = self.checks.run_test_run(&working_directory).await?;
        let test_fail_findings = finding_from_failed_tests(&test_results);
        let test_results_for_trace = test_results.clone();
        report = report.with_test_results(test_results).with_tests_collected(true);
        report = merge_test_fail_findings(report, test_fail_findings);

        let scan_findings = self.checks.run_code_scan(&working_directory).await?;
        report = replace_scan_findings(report, scan_findings).with_scan_collected(true);

        let file_diffs = self.diffs.collect_file_diffs(&working_directory, "HEAD").await?;
        report = report.with_file_diffs(file_diffs);

        if report.traceability().is_empty() {
            report = report.with_traceability(default_traceability(&test_results_for_trace));
        }

        self.reports.save(&project_id, card, &report).await?;
        let gate4_approved = card.approved_gates().is_approved(HumanGate::Verdict);
        Ok(RunCardReviewChecksOutput { report, gate4_approved, has_review_markdown: true })
    }
}

async fn resolve_working_directory(
    worktrees: &dyn WorktreeMetadataRepository,
    project_id: &ProjectId,
    card_id: &CardId,
    project_path: &str,
) -> Result<String, PortError> {
    if let Some(record) = worktrees.find_by_card(project_id, card_id).await? {
        return Ok(record.path().to_owned());
    }
    Ok(project_path.to_owned())
}

fn merge_test_fail_findings(
    report: CardReviewReport,
    test_fail_findings: Vec<ReviewFinding>,
) -> CardReviewReport {
    let mut kept: Vec<ReviewFinding> =
        report.findings().iter().filter(|f| !f.id().starts_with("test-")).cloned().collect();
    kept.extend(test_fail_findings);
    report.with_findings(kept)
}

fn replace_scan_findings(
    report: CardReviewReport,
    scan_findings: Vec<ReviewFinding>,
) -> CardReviewReport {
    let mut kept: Vec<ReviewFinding> =
        report.findings().iter().filter(|f| !f.id().starts_with("scan-")).cloned().collect();
    kept.extend(scan_findings);
    report.with_findings(kept)
}

fn default_traceability(test_results: &[TestLevelResult]) -> Vec<TraceabilityRow> {
    let unit_id = test_results.iter().find(|r| r.level() == TestLevel::Unit).map_or_else(
        || "unit-pending".to_owned(),
        |r| format!("unit-{}-{}", r.passed(), r.failed()),
    );
    vec![TraceabilityRow::new("AC-1").with_test_case(unit_id).with_task("TASK-1")]
}

fn finding_from_failed_tests(results: &[TestLevelResult]) -> Vec<ReviewFinding> {
    let mut findings = Vec::new();
    for row in results {
        if row.failed() > 0 {
            findings.push(
                ReviewFinding::new(
                    format!("test-{}", row.level().as_str()),
                    ReviewFindingSeverity::Blocker,
                    format!("{} test(s) failed at {} level", row.failed(), row.level().as_str()),
                )
                .with_location("tests", None),
            );
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use orch_domain::{CardReviewReport, ReviewFinding, ReviewFindingSeverity};

    use super::merge_test_fail_findings;

    #[test]
    fn merge_test_fail_findings_replaces_stale_test_blockers_on_rerun() {
        let blocker = ReviewFinding::new("test-unit", ReviewFindingSeverity::Blocker, "failed");
        let scan = ReviewFinding::new("scan-clippy", ReviewFindingSeverity::Major, "scan");
        let report = CardReviewReport::empty().with_findings(vec![blocker, scan]);
        let merged = merge_test_fail_findings(report, Vec::new());
        let ids: Vec<_> = merged.findings().iter().map(ReviewFinding::id).collect();
        assert!(!ids.iter().any(|id| id.starts_with("test-")));
        assert!(ids.contains(&"scan-clippy"));
    }

    #[test]
    fn merge_test_fail_findings_adds_new_test_blockers() {
        let report = CardReviewReport::empty();
        let fail = ReviewFinding::new("test-unit", ReviewFindingSeverity::Blocker, "failed");
        let merged = merge_test_fail_findings(report, vec![fail]);
        assert_eq!(merged.findings().len(), 1);
        assert_eq!(merged.findings()[0].id(), "test-unit");
    }
}
