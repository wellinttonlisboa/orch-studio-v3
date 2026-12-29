//! Trigger auto-fix iteration use case.

use crate::agent_profile::use_cases::{ResolveStageExecutionHandler, ResolveStageExecutionQuery};
use crate::agent_run::ports::{AgentRunExecutor, AgentRunRegistry, NewAgentRun};
use crate::board::ports::{BoardRepository, CardReviewReportStore};
use crate::board::use_cases::start_run_in_edit::{ensure_no_active_run, start_run_in_edit};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::services::CardFolder;
use domain::{
    AgentRunOwner, AgentRunSnapshot, CardId, CardReviewReport, CardStage, ProjectId, ReviewFinding,
};

pub struct TriggerCardAutoFixQuery {
    pub project_id: String,
    pub card_id: String,
    /// The findings a person picked. Without any, every one that blocks the verdict.
    pub finding_ids: Vec<String>,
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
        let picked = !query.finding_ids.is_empty();
        let to_fix: Vec<ReviewFinding> = report
            .findings()
            .iter()
            .filter(|own| !own.is_resolved())
            .filter(|own| {
                if picked {
                    query.finding_ids.iter().any(|id| id == own.id())
                } else {
                    own.blocks_verdict()
                }
            })
            .cloned()
            .collect();
        if to_fix.is_empty() {
            return Err(PortError::invalid("review.nothing_to_fix", ""));
        }
        // The limit is for what goes on by itself.
        if !picked && !report.auto_fix().can_iterate() {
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
        if !picked {
            let reason = to_fix.iter().map(ReviewFinding::id).collect::<Vec<_>>().join(", ");
            let auto_fix = report.auto_fix().clone().record_iteration(reason);
            report = report.with_auto_fix(auto_fix);
        }
        report = report.outdated();
        card.go_to(CardStage::Implement);
        let card_snapshot = card.clone();

        let task = execution.into_task(build_auto_fix_prompt(&to_fix));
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

fn build_auto_fix_prompt(findings: &[ReviewFinding]) -> String {
    let mut text =
        "Fix what the review of this card found, and only that. Edit the files directly, \
                    add or correct the test that proves each fix, and run the tests of what you \
                    touch. When one is not a problem, do not change the code: say why.\n"
            .to_owned();
    for finding in findings {
        let place = match (finding.file_path(), finding.line()) {
            (Some(path), Some(line)) => format!(" ({path}:{line})"),
            (Some(path), None) => format!(" ({path})"),
            _ => String::new(),
        };
        text += "\n- [";
        text += finding.severity().as_str();
        text += "] ";
        text += finding.message();
        text += &place;
        text += "\n";
        for more in [finding.explanation(), finding.suggestion()] {
            if !more.is_empty() {
                text += "  ";
                text += more;
                text += "\n";
            }
        }
    }
    text
}
