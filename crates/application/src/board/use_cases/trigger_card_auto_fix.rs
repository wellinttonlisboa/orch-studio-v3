//! Trigger auto-fix iteration use case.

use crate::agent_profile::use_cases::{ResolveStageExecutionHandler, ResolveStageExecutionQuery};
use crate::agent_run::ports::{AgentRunExecutor, AgentRunRegistry, NewAgentRun};
use crate::board::ports::{BoardRepository, CardReviewReportStore};
use crate::board::use_cases::start_run_in_edit::{ensure_no_active_run, start_run_in_edit};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::services::CardFolder;
use domain::{
    AgentRunOwner, AgentRunSnapshot, CardId, CardReviewReport, CardStage, ProjectId,
    ReviewFindingSeverity,
};

pub struct TriggerCardAutoFixQuery {
    pub project_id: String,
    pub card_id: String,
}

pub struct TriggerCardAutoFixOutput {
    pub report: CardReviewReport,
    pub run: AgentRunSnapshot,
}

pub struct TriggerCardAutoFixHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    reports: &'a dyn CardReviewReportStore,
    executor: &'a dyn AgentRunExecutor,
    runs: &'a dyn AgentRunRegistry,
    execution: ResolveStageExecutionHandler<'a>,
    folders: CardFolder<'a>,
}

impl<'a> TriggerCardAutoFixHandler<'a> {
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        reports: &'a dyn CardReviewReportStore,
        executor: &'a dyn AgentRunExecutor,
        runs: &'a dyn AgentRunRegistry,
        execution: ResolveStageExecutionHandler<'a>,
        folders: CardFolder<'a>,
    ) -> Self {
        Self { projects, boards, reports, executor, runs, execution, folders }
    }

    pub async fn handle(
        &self,
        query: TriggerCardAutoFixQuery,
    ) -> Result<TriggerCardAutoFixOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let board = self.boards.load(&project_id).await?;
        let card = board.card(&card_id).ok_or_else(|| PortError::missing("card.not_found", ""))?;
        ensure_no_active_run(self.runs, &project_id, &card_id, card.title()).await?;
        // Making a folder may ask the server, and nobody should wait for the board meanwhile.
        let working_directory =
            self.folders.for_agent(&project, &card_id, CardStage::Implement).await?;
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::missing("card.not_found", ""))?;
        ensure_no_active_run(self.runs, &project_id, &card_id, card.title()).await?;
        let mut report = self.reports.load(&project_id, card).await?;
        if report.open_blockers() == 0 && report.open_majors() == 0 {
            return Err(PortError::invalid("review.nothing_to_fix", ""));
        }
        if !report.auto_fix().can_iterate() {
            return Err(PortError::invalid("review.fix_limit", ""));
        }
        let execution = self
            .execution
            .handle(ResolveStageExecutionQuery {
                project_id: project_id.as_str().to_owned(),
                card_id: card_id.clone(),
                stage: CardStage::Implement,
                profile_slug: None,
                provider_slug: None,
            })
            .await?;
        let reason = format!(
            "auto-fix iteration {} targeting {} blocker(s) and {} major(s)",
            report.auto_fix().iteration().saturating_add(1),
            report.open_blockers(),
            report.open_majors()
        );
        let auto_fix = report.auto_fix().clone().record_iteration(reason.clone());
        report = report.with_auto_fix(auto_fix);
        card.go_to(CardStage::Implement).map_err(PortError::rejected)?;
        let card_snapshot = card.clone();

        let task = execution.into_task(build_auto_fix_prompt(&report));
        let snapshot = start_run_in_edit(
            edit,
            self.executor,
            NewAgentRun {
                id: self.executor.next_id()?,
                project_id: project_id.clone(),
                owner: AgentRunOwner::Card(card_id),
                stage: Some(CardStage::Implement),
                working_directory,
                task,
            },
        )
        .await?;
        self.reports.save(&project_id, &card_snapshot, &report).await?;
        Ok(TriggerCardAutoFixOutput { report, run: snapshot })
    }
}

fn build_auto_fix_prompt(report: &domain::CardReviewReport) -> String {
    let mut lines = vec!["Fix the following guided review findings:".to_owned()];
    for finding in report.findings() {
        if finding.is_resolved() {
            continue;
        }
        if !matches!(
            finding.severity(),
            ReviewFindingSeverity::Blocker | ReviewFindingSeverity::Major
        ) {
            continue;
        }
        let location = finding.file_path().map_or_else(String::new, |p| format!(" ({p})"));
        lines.push(format!(
            "- [{}] {}{}",
            finding.severity().as_str(),
            finding.message(),
            location
        ));
    }
    lines.join("\n")
}
