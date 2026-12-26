//! [`ListAttentionFeedHandler`].

use crate::board::ports::BoardRepository;
use crate::flow::ports::{AgentQuestionRepository, ApprovalRepository};
use crate::flow::use_cases::evaluate_card_gates::{
    EvaluateCardGatesHandler, EvaluateCardGatesQuery,
};
use crate::notifications::ports::AttentionAcknowledgementRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use orch_domain::{
    AgentQuestionStatus, ApprovalStatus, AttentionItem, AttentionItemId, AttentionItemParams,
    AttentionKind, AttentionSeverity, AttentionTarget, CardId, CardStage, ProjectId,
};

/// Input for building the attention feed.
#[derive(Debug, Clone, Copy, Default)]
pub struct ListAttentionFeedQuery;

/// Aggregated attention feed rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListAttentionFeedOutput {
    /// Items sorted by creation time.
    pub items: Vec<AttentionItem>,
}

/// Builds the cross-project attention feed.
pub struct ListAttentionFeedHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    approvals: &'a dyn ApprovalRepository,
    questions: &'a dyn AgentQuestionRepository,
    gates: EvaluateCardGatesHandler<'a>,
    acknowledgements: &'a dyn AttentionAcknowledgementRepository,
    clock: &'a dyn Clock,
}

impl<'a> ListAttentionFeedHandler<'a> {
    /// Creates the handler.
    pub fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        approvals: &'a dyn ApprovalRepository,
        questions: &'a dyn AgentQuestionRepository,
        gates: EvaluateCardGatesHandler<'a>,
        acknowledgements: &'a dyn AttentionAcknowledgementRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, boards, approvals, questions, gates, acknowledgements, clock }
    }

    /// Aggregates actionable items across registered projects.
    pub async fn handle(
        &self,
        _query: ListAttentionFeedQuery,
    ) -> Result<ListAttentionFeedOutput, PortError> {
        let mut items = Vec::new();
        let feed_now = i64::try_from(self.clock.unix_millis())
            .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
        let projects = self.projects.list().await?;
        for project in &projects {
            let project_id = project.id().clone();
            let pid = project_id.as_str().to_owned();
            for approval in self.approvals.list(&project_id).await? {
                if approval.status() != ApprovalStatus::Pending || !approval.required() {
                    continue;
                }
                let item_id = AttentionItemId::new(format!("approval-{}", approval.id().as_str()))
                    .map_err(|e| PortError::Validation(e.to_string()))?;
                if self.is_acknowledged(&item_id).await? {
                    continue;
                }
                let title = format!("Approval: {}", approval.scope().label());
                let target = card_target(approval.card_id())?;
                let item = AttentionItem::from_params(AttentionItemParams {
                    id: item_id,
                    project_id: project_id.clone(),
                    card_id: Some(approval.card_id().clone()),
                    kind: AttentionKind::PendingApproval,
                    severity: AttentionSeverity::Warning,
                    target,
                    title,
                    created_at_unix_ms: approval.created_at_unix_ms(),
                    acknowledged_at_unix_ms: None,
                })
                .map_err(|e| PortError::Validation(e.to_string()))?;
                items.push(item);
            }
            for question in self.agent_questions_list(&project_id).await? {
                if question.status() != AgentQuestionStatus::Open || !question.blocking() {
                    continue;
                }
                let item_id = AttentionItemId::new(format!("question-{}", question.id().as_str()))
                    .map_err(|e| PortError::Validation(e.to_string()))?;
                if self.is_acknowledged(&item_id).await? {
                    continue;
                }
                let target = card_target(question.card_id())?;
                let item = AttentionItem::from_params(AttentionItemParams {
                    id: item_id,
                    project_id: project_id.clone(),
                    card_id: Some(question.card_id().clone()),
                    kind: AttentionKind::BlockingQuestion,
                    severity: AttentionSeverity::Critical,
                    target,
                    title: question.prompt().to_owned(),
                    created_at_unix_ms: question.created_at_unix_ms(),
                    acknowledged_at_unix_ms: None,
                })
                .map_err(|e| PortError::Validation(e.to_string()))?;
                items.push(item);
            }
            let board = self.boards.load(&project_id).await?;
            for card in board.cards() {
                // Before production there is nothing to complete yet.
                if card.stage() == CardStage::Done || !card.is_in_production() {
                    continue;
                }
                let eval = self
                    .gates
                    .handle(EvaluateCardGatesQuery {
                        project_id: pid.clone(),
                        card_id: card.id().as_str().to_owned(),
                        gate: "complete_card".into(),
                    })
                    .await?;
                if eval.evaluation.allowed() {
                    continue;
                }
                let item_id = AttentionItemId::new(format!(
                    "gate-{}-{}",
                    project_id.as_str(),
                    card.id().as_str()
                ))
                .map_err(|e| PortError::Validation(e.to_string()))?;
                if self.is_acknowledged(&item_id).await? {
                    continue;
                }
                let title = format!("Gate blocked: {}", card.title());
                let target = card_target(card.id())?;
                let item = AttentionItem::from_params(AttentionItemParams {
                    id: item_id,
                    project_id: project_id.clone(),
                    card_id: Some(card.id().clone()),
                    kind: AttentionKind::BlockedGate,
                    severity: AttentionSeverity::Critical,
                    target,
                    title,
                    created_at_unix_ms: feed_now,
                    acknowledged_at_unix_ms: None,
                })
                .map_err(|e| PortError::Validation(e.to_string()))?;
                items.push(item);
            }
        }
        items.sort_by_key(AttentionItem::created_at_unix_ms);
        Ok(ListAttentionFeedOutput { items })
    }

    async fn is_acknowledged(&self, item_id: &AttentionItemId) -> Result<bool, PortError> {
        Ok(self.acknowledgements.acknowledged_at(item_id).await?.is_some())
    }

    async fn agent_questions_list(
        &self,
        project_id: &ProjectId,
    ) -> Result<Vec<orch_domain::AgentQuestion>, PortError> {
        self.questions.list(project_id).await
    }
}

fn card_target(card_id: &CardId) -> Result<AttentionTarget, PortError> {
    AttentionTarget::new(format!("/board/{}", card_id.as_str()), None)
        .map_err(|e| PortError::Validation(e.to_string()))
}
