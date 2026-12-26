//! [`TriggerCardAutoFixHandler`].

use orch_domain::{
    AgentTask, CardId, CardPhase, CardStatus, ProjectId, ReviewFindingSeverity, StageBinding,
};

use super::output::TriggerCardAutoFixOutput;
use super::query::TriggerCardAutoFixQuery;
use crate::agent_profile::use_cases::{ResolveStageExecutionHandler, ResolveStageExecutionQuery};
use crate::board::ports::{
    AgentRunExecutor, AgentRunRegistry, BoardRepository, CardReviewReportStore,
};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

pub struct TriggerCardAutoFixHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    reports: &'a dyn CardReviewReportStore,
    executor: &'a dyn AgentRunExecutor,
    runs: &'a dyn AgentRunRegistry,
    execution: ResolveStageExecutionHandler<'a>,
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
    ) -> Self {
        Self { projects, boards, reports, executor, runs, execution }
    }

    pub async fn handle(
        &self,
        query: TriggerCardAutoFixQuery,
    ) -> Result<TriggerCardAutoFixOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.runs.active_for_card(&project_id, &card_id).await?.is_some() {
            return Err(PortError::Validation("card already has active run".to_owned()));
        }
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        let mut board = self.boards.load(&project_id).await?;
        let card = board
            .card_mut(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let mut report = self.reports.load(&project_id, card).await?;
        if report.open_blockers() == 0 && report.open_majors() == 0 {
            return Err(PortError::Validation("no blocker or major findings".to_owned()));
        }
        if !report.auto_fix().can_iterate() {
            return Err(PortError::Validation("auto-fix loop exhausted".to_owned()));
        }
        let settings = self
            .execution
            .handle(ResolveStageExecutionQuery {
                project_id: project_id.as_str().to_owned(),
                stage: StageBinding::Implement,
                provider_slug: query.provider_slug.clone(),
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
        self.reports.save(&project_id, card, &report).await?;

        card.set_phase(CardPhase::Implement).map_err(|e| PortError::Validation(e.to_string()))?;
        card.transition_to(CardStatus::WithAgent)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let card_snapshot = card.clone();
        self.boards.save(&board).await?;

        let task = AgentTask {
            provider_slug: query.provider_slug,
            prompt: build_auto_fix_prompt(&report),
            settings,
        };
        let snapshot = self
            .executor
            .start(&project_id, &card_snapshot, CardPhase::Implement, project.path().as_str(), task)
            .await?;
        self.runs.upsert(&project_id, snapshot.clone()).await?;
        Ok(TriggerCardAutoFixOutput { report, run: snapshot })
    }
}

fn build_auto_fix_prompt(report: &orch_domain::CardReviewReport) -> String {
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
