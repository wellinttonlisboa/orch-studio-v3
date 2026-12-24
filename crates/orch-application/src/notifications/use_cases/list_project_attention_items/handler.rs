//! [`ListProjectAttentionItemsHandler`].

use orch_domain::{
    AgentQuestionStatus, AgentRunStatus, ApprovalStatus, AttentionItem, AttentionItemId,
    AttentionItemParams, AttentionKind, AttentionSeverity, AttentionTarget, CardStatus, HumanGate,
    ProjectId, ValidationCheckStatus,
};

use super::handler_dependencies::ListProjectAttentionItemsDependencies;
use super::output::ListProjectAttentionItemsOutput;
use super::query::ListProjectAttentionItemsQuery;
use crate::board::ports::{AgentRunRegistry, BoardRepository, CardRolloutStore};
use crate::flow::ports::{AgentQuestionRepository, ApprovalRepository};
use crate::flow::use_cases::evaluate_card_gates::{
    EvaluateCardGatesHandler, EvaluateCardGatesQuery,
};
use crate::notifications::ports::AttentionAcknowledgementRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use orch_domain::CardId;

/// Aggregates actionable attention items for one project.
pub struct ListProjectAttentionItemsHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    rollouts: &'a dyn CardRolloutStore,
    runs: &'a dyn AgentRunRegistry,
    approvals: &'a dyn ApprovalRepository,
    questions: &'a dyn AgentQuestionRepository,
    gates: EvaluateCardGatesHandler<'a>,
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
            rollouts: deps.rollouts,
            runs: deps.runs,
            approvals: deps.approvals,
            questions: deps.questions,
            gates: deps.gates,
            acknowledgements: deps.acknowledgements,
            clock: deps.clock,
        }
    }

    /// Lists attention items for the given project.
    pub async fn handle(
        &self,
        query: ListProjectAttentionItemsQuery,
    ) -> Result<ListProjectAttentionItemsOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        self.projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        let pid = project_id.as_str().to_owned();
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
                        .map_err(|e| PortError::Validation(e.to_string()))?,
                    project_id: project_id.clone(),
                    card_id: Some(approval.card_id().clone()),
                    kind: AttentionKind::PendingApproval,
                    severity: AttentionSeverity::Warning,
                    target: card_target(approval.card_id(), Some("refine"))?,
                    title: format!("Approval: {}", approval.scope().label()),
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
                        .map_err(|e| PortError::Validation(e.to_string()))?,
                    project_id: project_id.clone(),
                    card_id: Some(question.card_id().clone()),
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
        for card in board.cards() {
            if matches!(card.status(), CardStatus::WithAgent | CardStatus::WithYou) {
                for gate in
                    [HumanGate::Spec, HumanGate::Plan, HumanGate::Prompts, HumanGate::Verdict]
                {
                    if card.approved_gates().is_approved(gate) {
                        continue;
                    }
                    let gate_token = gate.as_str();
                    let eval = self
                        .gates
                        .handle(EvaluateCardGatesQuery {
                            project_id: pid.clone(),
                            card_id: card.id().as_str().to_owned(),
                            gate: gate_token.to_owned(),
                        })
                        .await?;
                    if eval.evaluation.allowed() {
                        continue;
                    }
                    self.push_unless_acknowledged(
                        &mut items,
                        AttentionItemParams {
                            id: AttentionItemId::new(format!(
                                "human-gate-{}-{}-{}",
                                project_id.as_str(),
                                card.id().as_str(),
                                gate_token
                            ))
                            .map_err(|e| PortError::Validation(e.to_string()))?,
                            project_id: project_id.clone(),
                            card_id: Some(card.id().clone()),
                            kind: AttentionKind::BlockedGate,
                            severity: AttentionSeverity::Critical,
                            target: card_target(card.id(), Some("refine"))?,
                            title: format!("Gate blocked ({gate_token}): {}", card.title()),
                            created_at_unix_ms: feed_now,
                            acknowledged_at_unix_ms: None,
                        },
                    )
                    .await?;
                }
            }

            if card.status() == CardStatus::Staging {
                let Ok(rollout) = self.rollouts.load(&project_id, card, None).await else {
                    continue;
                };
                {
                    let rollout = &rollout;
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
                                .map_err(|e| PortError::Validation(e.to_string()))?,
                                project_id: project_id.clone(),
                                card_id: Some(card.id().clone()),
                                kind: AttentionKind::RolloutValidation,
                                severity: AttentionSeverity::Warning,
                                target: card_target(card.id(), Some("rollout"))?,
                                title: format!("Homolog validation: {}", validation.label()),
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
                                .map_err(|e| PortError::Validation(e.to_string()))?,
                                project_id: project_id.clone(),
                                card_id: Some(card.id().clone()),
                                kind: AttentionKind::ReadyToRelease,
                                severity: AttentionSeverity::Info,
                                target: card_target(card.id(), Some("rollout"))?,
                                title: format!("Ready to release: {}", card.title()),
                                created_at_unix_ms: feed_now,
                                acknowledged_at_unix_ms: None,
                            },
                        )
                        .await?;
                    }
                }
            }
        }

        for run in self.runs.list_for_project(&project_id).await? {
            if run.status() != AgentRunStatus::Failed {
                continue;
            }
            self.push_unless_acknowledged(
                &mut items,
                AttentionItemParams {
                    id: AttentionItemId::new(format!(
                        "failed-run-{}-{}",
                        project_id.as_str(),
                        run.id().as_str()
                    ))
                    .map_err(|e| PortError::Validation(e.to_string()))?,
                    project_id: project_id.clone(),
                    card_id: Some(run.card_id().clone()),
                    kind: AttentionKind::FailedRun,
                    severity: AttentionSeverity::Critical,
                    target: card_target(run.card_id(), Some("live"))?,
                    title: format!("Agent run failed: {}", run.current_task()),
                    created_at_unix_ms: i64::try_from(run.started_at_unix_ms()).unwrap_or(i64::MAX),
                    acknowledged_at_unix_ms: None,
                },
            )
            .await?;
        }

        items.sort_by_key(AttentionItem::created_at_unix_ms);
        Ok(ListProjectAttentionItemsOutput { items })
    }

    async fn push_unless_acknowledged(
        &self,
        items: &mut Vec<AttentionItem>,
        params: AttentionItemParams,
    ) -> Result<(), PortError> {
        if self.is_acknowledged(&params.id).await? {
            return Ok(());
        }
        let item =
            AttentionItem::from_params(params).map_err(|e| PortError::Validation(e.to_string()))?;
        items.push(item);
        Ok(())
    }

    async fn is_acknowledged(&self, item_id: &AttentionItemId) -> Result<bool, PortError> {
        Ok(self.acknowledgements.acknowledged_at(item_id).await?.is_some())
    }
}

fn card_target(card_id: &CardId, tab: Option<&str>) -> Result<AttentionTarget, PortError> {
    AttentionTarget::new(format!("/board/{}", card_id.as_str()), tab.map(str::to_owned))
        .map_err(|e| PortError::Validation(e.to_string()))
}
