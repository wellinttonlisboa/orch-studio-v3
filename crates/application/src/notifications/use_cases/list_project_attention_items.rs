//! Project-scoped attention queue aggregation.

use std::collections::HashSet;

use crate::agent_run::ports::{AgentRunHistory, AgentRunRegistry, PlanReminderRepository};
use crate::agent_session::ports::AgentSessionRepository;
use crate::automations::ports::{AutomationRunListCriteria, AutomationRunRepository};
use crate::board::ports::{BoardRepository, CardRolloutStore};
use crate::board::situation::CardSituationReader;
use crate::flow::ports::{AgentQuestionRepository, ApprovalRepository};
use crate::notifications::ports::AttentionAcknowledgementRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use domain::{
    AgentQuestionStatus, AgentRunOwner, AgentRunSnapshot, AgentRunStatus, ApprovalStatus,
    AttentionItem, AttentionItemId, AttentionItemParams, AttentionKind, AttentionSeverity,
    AttentionTarget, AutomationRun, AutomationRunStatus, Board, Card, CardId, CardStage, HumanGate,
    PlanReminder, ProjectId, ValidationCheckStatus,
};

const RECENT_AUTOMATION_RUNS: u32 = 100;

/// Lists attention items for one active project.
pub struct ListProjectAttentionItemsQuery {
    /// Registered project id.
    pub project_id: String,
}

/// Attention items for one project.
pub struct ListProjectAttentionItemsOutput {
    /// Sorted attention items (severity, recency).
    pub items: Vec<AttentionItem>,
}

/// Injected ports for project-scoped attention aggregation.
pub struct ListProjectAttentionItemsDependencies<'a> {
    /// Registered projects.
    pub projects: &'a dyn ProjectRepository,
    /// Board persistence.
    pub boards: &'a dyn BoardRepository,
    /// What is going on around the cards.
    pub situations: CardSituationReader<'a>,
    /// Rollout store.
    pub rollouts: &'a dyn CardRolloutStore,
    /// Agent run registry.
    pub runs: &'a dyn AgentRunRegistry,
    /// Runs that ended.
    pub history: &'a dyn AgentRunHistory,
    /// Plans that a person waits for.
    pub reminders: &'a dyn PlanReminderRepository,
    /// Conversations with agents.
    pub sessions: &'a dyn AgentSessionRepository,
    /// Approvals.
    pub approvals: &'a dyn ApprovalRepository,
    /// Blocking questions.
    pub questions: &'a dyn AgentQuestionRepository,
    /// What the automations did.
    pub automation_runs: &'a dyn AutomationRunRepository,
    /// Acknowledgement store.
    pub acknowledgements: &'a dyn AttentionAcknowledgementRepository,
    /// Clock.
    pub clock: &'a dyn Clock,
}

/// Aggregates actionable attention items for one project.
pub struct ListProjectAttentionItemsHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    situations: CardSituationReader<'a>,
    rollouts: &'a dyn CardRolloutStore,
    runs: &'a dyn AgentRunRegistry,
    history: &'a dyn AgentRunHistory,
    reminders: &'a dyn PlanReminderRepository,
    sessions: &'a dyn AgentSessionRepository,
    approvals: &'a dyn ApprovalRepository,
    questions: &'a dyn AgentQuestionRepository,
    automation_runs: &'a dyn AutomationRunRepository,
    acknowledgements: &'a dyn AttentionAcknowledgementRepository,
    clock: &'a dyn Clock,
}

impl<'a> ListProjectAttentionItemsHandler<'a> {
    /// Builds the handler from shared runtime dependencies.
    #[must_use]
    pub fn from_dependencies(deps: ListProjectAttentionItemsDependencies<'a>) -> Self {
        Self {
            projects: deps.projects,
            boards: deps.boards,
            situations: deps.situations,
            rollouts: deps.rollouts,
            runs: deps.runs,
            history: deps.history,
            reminders: deps.reminders,
            sessions: deps.sessions,
            approvals: deps.approvals,
            questions: deps.questions,
            automation_runs: deps.automation_runs,
            acknowledgements: deps.acknowledgements,
            clock: deps.clock,
        }
    }

    /// Lists attention items for the given project.
    pub async fn handle(
        &self,
        query: ListProjectAttentionItemsQuery,
    ) -> Result<ListProjectAttentionItemsOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        self.projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let feed_now = i64::try_from(self.clock.unix_millis())
            .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;

        let mut items = Vec::new();

        for approval in self.approvals.list(&project_id).await? {
            if approval.status() != ApprovalStatus::Pending || !approval.required() {
                continue;
            }
            self.push_unless_acknowledged(
                &mut items,
                AttentionItemParams {
                    id: AttentionItemId::new(format!("approval-{}", approval.id().as_str()))
                        .map_err(PortError::rejected)?,
                    project_id: project_id.clone(),
                    card_id: Some(approval.card_id().clone()),
                    subject_id: Some(approval.id().as_str().to_owned()),
                    kind: AttentionKind::PendingApproval,
                    severity: AttentionSeverity::Warning,
                    target: card_target(approval.card_id(), Some("refine"))?,
                    title: approval.scope().label().to_owned(),
                    created_at_unix_ms: approval.created_at_unix_ms(),
                    acknowledged_at_unix_ms: None,
                },
            )
            .await?;
        }

        for question in self.questions.list(&project_id).await? {
            if question.status() != AgentQuestionStatus::Open || !question.blocking() {
                continue;
            }
            self.push_unless_acknowledged(
                &mut items,
                AttentionItemParams {
                    id: AttentionItemId::new(format!("question-{}", question.id().as_str()))
                        .map_err(PortError::rejected)?,
                    project_id: project_id.clone(),
                    card_id: Some(question.card_id().clone()),
                    subject_id: Some(question.id().as_str().to_owned()),
                    kind: AttentionKind::BlockingQuestion,
                    severity: AttentionSeverity::Critical,
                    target: card_target(question.card_id(), Some("live"))?,
                    title: question.prompt().to_owned(),
                    created_at_unix_ms: question.created_at_unix_ms(),
                    acknowledged_at_unix_ms: None,
                },
            )
            .await?;
        }

        let board = self.boards.load(&project_id).await?;
        let situations = self.situations.of_project(&project_id).await?;
        for card in board.cards() {
            if let Some(gate) = situations.of(card).await?.pending_gate {
                self.push_unless_acknowledged(
                    &mut items,
                    AttentionItemParams {
                        id: AttentionItemId::new(format!(
                            "human-gate-{}-{}-{}",
                            project_id.as_str(),
                            card.id().as_str(),
                            gate.as_str()
                        ))
                        .map_err(PortError::rejected)?,
                        project_id: project_id.clone(),
                        card_id: Some(card.id().clone()),
                        subject_id: Some(gate.as_str().to_owned()),
                        kind: AttentionKind::BlockedGate,
                        severity: AttentionSeverity::Critical,
                        target: card_target(card.id(), Some(human_gate_tab(gate)))?,
                        title: card.title().to_owned(),
                        created_at_unix_ms: feed_now,
                        acknowledged_at_unix_ms: None,
                    },
                )
                .await?;
            }

            if card.stage() == CardStage::Release && !card.is_in_production() {
                let rollout = self.rollouts.load(&project_id, card, None).await?;
                for validation in rollout.validations() {
                    if validation.status() != ValidationCheckStatus::Pending {
                        continue;
                    }
                    self.push_unless_acknowledged(
                        &mut items,
                        AttentionItemParams {
                            id: AttentionItemId::new(format!(
                                "rollout-val-{}-{}-{}",
                                project_id.as_str(),
                                card.id().as_str(),
                                validation.id()
                            ))
                            .map_err(PortError::rejected)?,
                            project_id: project_id.clone(),
                            card_id: Some(card.id().clone()),
                            subject_id: None,
                            kind: AttentionKind::RolloutValidation,
                            severity: AttentionSeverity::Warning,
                            target: card_target(card.id(), Some("rollout"))?,
                            title: validation.name().to_owned(),
                            created_at_unix_ms: feed_now,
                            acknowledged_at_unix_ms: None,
                        },
                    )
                    .await?;
                }
                let validations_done = rollout
                    .validations()
                    .iter()
                    .all(|v| v.status() == ValidationCheckStatus::Passed);
                if validations_done && rollout.homolog().is_some() {
                    self.push_unless_acknowledged(
                        &mut items,
                        AttentionItemParams {
                            id: AttentionItemId::new(format!(
                                "ready-release-{}-{}",
                                project_id.as_str(),
                                card.id().as_str()
                            ))
                            .map_err(PortError::rejected)?,
                            project_id: project_id.clone(),
                            card_id: Some(card.id().clone()),
                            subject_id: None,
                            kind: AttentionKind::ReadyToRelease,
                            severity: AttentionSeverity::Info,
                            target: card_target(card.id(), Some("rollout"))?,
                            title: card.title().to_owned(),
                            created_at_unix_ms: feed_now,
                            acknowledged_at_unix_ms: None,
                        },
                    )
                    .await?;
                }
            }
        }

        // A failure that a later run solved, or of a stage the card left, asks for nobody.
        let failed = board
            .cards()
            .iter()
            .filter_map(|card| situations.last_run(card))
            .filter(|run| run.status() == AgentRunStatus::Failed)
            .map(|run| (run.clone(), AttentionKind::FailedRun));
        let runs = self.runs.list_for_project(&project_id).await?;
        let waiting = runs
            .into_iter()
            .filter(AgentRunSnapshot::waits_for_person)
            .map(|run| (run, AttentionKind::AgentRequest));
        for (run, kind) in waiting.chain(failed) {
            let id = if kind == AttentionKind::FailedRun { "failed-run" } else { "waiting-run" };
            let Some((target, title)) = self.work_of(&project_id, &board, run.owner()).await?
            else {
                continue;
            };
            self.push_unless_acknowledged(
                &mut items,
                AttentionItemParams {
                    id: AttentionItemId::new(format!(
                        "{id}-{}-{}",
                        project_id.as_str(),
                        run.id().as_str()
                    ))
                    .map_err(PortError::rejected)?,
                    project_id: project_id.clone(),
                    card_id: run.card_id().cloned(),
                    subject_id: Some(run.id().as_str().to_owned()),
                    kind,
                    severity: AttentionSeverity::Critical,
                    target,
                    title,
                    created_at_unix_ms: i64::try_from(run.started_at_unix_ms()).unwrap_or(i64::MAX),
                    acknowledged_at_unix_ms: None,
                },
            )
            .await?;
        }

        for reminder in self.plans_that_are_back(&project_id).await? {
            let Some((target, title)) = self.work_of(&project_id, &board, &reminder.owner).await?
            else {
                continue;
            };
            let card_id = match &reminder.owner {
                AgentRunOwner::Card(card_id) => Some(card_id.clone()),
                AgentRunOwner::Conversation(_) => None,
            };
            self.push_unless_acknowledged(
                &mut items,
                AttentionItemParams {
                    id: AttentionItemId::new(format!("plan-back-{}", reminder.run_id.as_str()))
                        .map_err(PortError::rejected)?,
                    project_id: project_id.clone(),
                    card_id,
                    subject_id: Some(reminder.run_id.as_str().to_owned()),
                    kind: AttentionKind::PlanIsBack,
                    severity: AttentionSeverity::Info,
                    target,
                    title,
                    created_at_unix_ms: i64::try_from(reminder.back_at_unix_ms).unwrap_or(i64::MAX),
                    acknowledged_at_unix_ms: None,
                },
            )
            .await?;
        }

        for run in self.failed_automations(&project_id).await? {
            self.push_unless_acknowledged(
                &mut items,
                AttentionItemParams {
                    id: AttentionItemId::new(format!("failed-{}", run.id().as_str()))
                        .map_err(PortError::rejected)?,
                    project_id: project_id.clone(),
                    card_id: None,
                    subject_id: None,
                    kind: AttentionKind::FailedAutomation,
                    severity: AttentionSeverity::Warning,
                    target: AttentionTarget::new("/automations".to_owned(), None)
                        .map_err(PortError::rejected)?,
                    title: run.source_name().to_owned(),
                    created_at_unix_ms: run.finished_at_unix_ms(),
                    acknowledged_at_unix_ms: None,
                },
            )
            .await?;
        }

        items.sort_by_key(AttentionItem::created_at_unix_ms);
        Ok(ListProjectAttentionItemsOutput { items })
    }

    /// Where the work of a run is, and its name. Nothing when it is gone.
    async fn work_of(
        &self,
        project_id: &ProjectId,
        board: &Board,
        owner: &AgentRunOwner,
    ) -> Result<Option<(AttentionTarget, String)>, PortError> {
        match owner {
            AgentRunOwner::Card(card_id) => {
                let title = board.card(card_id).map_or("", Card::title);
                Ok(Some((card_target(card_id, Some("live"))?, title.to_owned())))
            }
            AgentRunOwner::Conversation(session_id) => {
                let Some(session) = self.sessions.get(project_id, session_id).await? else {
                    return Ok(None);
                };
                let route = format!("/sessions/{}", session_id.as_str());
                let target = AttentionTarget::new(route, None).map_err(PortError::rejected)?;
                Ok(Some((target, session.title().to_owned())))
            }
        }
    }

    /// Plans that a person waits for and that are back, unless the work went on already.
    async fn plans_that_are_back(
        &self,
        project_id: &ProjectId,
    ) -> Result<Vec<PlanReminder>, PortError> {
        let now = self.clock.unix_millis();
        let mut back = Vec::new();
        for reminder in self.reminders.list(project_id).await? {
            if !reminder.is_due(now)
                || self.runs.active(project_id, &reminder.owner).await?.is_some()
            {
                continue;
            }
            let last = self.history.list(project_id, &reminder.owner).await?;
            if last.first().is_some_and(|last| last.snapshot.id() == &reminder.run_id) {
                back.push(reminder);
            }
        }
        Ok(back)
    }

    /// The automations of the project, and the ones of every project, that failed the last time.
    async fn failed_automations(
        &self,
        project_id: &ProjectId,
    ) -> Result<Vec<AutomationRun>, PortError> {
        let recent = |project_id| AutomationRunListCriteria {
            project_id,
            source_kind: None,
            limit: RECENT_AUTOMATION_RUNS,
        };
        let own = recent(Some(project_id.as_str().to_owned()));
        let mut runs = self.automation_runs.list(&own).await?;
        let all = self.automation_runs.list(&recent(None)).await?;
        runs.extend(all.into_iter().filter(|run| run.project_id().is_none()));
        // The newest of each one comes first.
        let mut seen = HashSet::new();
        runs.retain(|run| {
            run.status() != AutomationRunStatus::Skipped && seen.insert(run.source_id().to_owned())
        });
        runs.retain(|run| run.status() == AutomationRunStatus::Failed);
        Ok(runs)
    }

    async fn push_unless_acknowledged(
        &self,
        items: &mut Vec<AttentionItem>,
        params: AttentionItemParams,
    ) -> Result<(), PortError> {
        if self.is_acknowledged(&params.id).await? {
            return Ok(());
        }
        let item = AttentionItem::from_params(params).map_err(PortError::rejected)?;
        items.push(item);
        Ok(())
    }

    async fn is_acknowledged(&self, item_id: &AttentionItemId) -> Result<bool, PortError> {
        Ok(self.acknowledgements.acknowledged_at(item_id).await?.is_some())
    }
}

fn human_gate_tab(gate: HumanGate) -> &'static str {
    match gate {
        HumanGate::Spec => "refine",
        HumanGate::Plan => "plan",
        HumanGate::Prompts => "prompts",
        HumanGate::Verdict => "review",
        HumanGate::HomologDeployValidate | HumanGate::ProductionDeploy => "rollout",
    }
}

fn card_target(card_id: &CardId, tab: Option<&str>) -> Result<AttentionTarget, PortError> {
    AttentionTarget::new(format!("/board/{}", card_id.as_str()), tab.map(str::to_owned))
        .map_err(PortError::rejected)
}
