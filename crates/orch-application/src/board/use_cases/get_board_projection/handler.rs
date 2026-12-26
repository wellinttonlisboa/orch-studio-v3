//! [`GetBoardProjectionHandler`].

use orch_domain::agent_run::AgentRunStatus;
use orch_domain::count_unresolved_clarifications;
use orch_domain::{
    BoardColumn, CardReviewPlannerSnapshot, CardRolloutPlannerSnapshot, HumanGate, NeedsYouSignals,
    NextCardActivity, ProjectId, project_board_column, project_card_journey_steps,
};

use super::output::{BoardProjectionCard, GetBoardProjectionOutput};
use super::query::GetBoardProjectionQuery;
use crate::board::ports::{
    AgentRunRegistry, BoardRepository, CardArtifactStore, CardReviewReportStore, CardRolloutStore,
    LabelGroupRepository,
};
use crate::flow::ports::ApprovalRepository;
use crate::shared::ports::PortError;
use orch_domain::CardReconciliationInput;
use orch_domain::CardReconciliationPlanner;

const AGENT_WIP_LIMIT: u32 = 2;

/// Builds the five-column Kanban projection with journey metadata.
pub struct GetBoardProjectionHandler<'a> {
    boards: &'a dyn BoardRepository,
    artifacts: &'a dyn CardArtifactStore,
    reports: &'a dyn CardReviewReportStore,
    rollouts: &'a dyn CardRolloutStore,
    runs: &'a dyn AgentRunRegistry,
    flow_approvals: &'a dyn ApprovalRepository,
    labels: &'a dyn LabelGroupRepository,
}

impl<'a> GetBoardProjectionHandler<'a> {
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        artifacts: &'a dyn CardArtifactStore,
        reports: &'a dyn CardReviewReportStore,
        rollouts: &'a dyn CardRolloutStore,
        runs: &'a dyn AgentRunRegistry,
        flow_approvals: &'a dyn ApprovalRepository,
        labels: &'a dyn LabelGroupRepository,
    ) -> Self {
        Self { boards, artifacts, reports, rollouts, runs, flow_approvals, labels }
    }

    pub async fn handle(
        &self,
        query: GetBoardProjectionQuery,
    ) -> Result<GetBoardProjectionOutput, PortError> {
        let project_id = ProjectId::new(query.project_id.clone())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let flow_rows = self.flow_approvals.list(&project_id).await?;
        let label_groups = self.labels.list_for_scope(Some(&project_id)).await?;
        let mut cards = Vec::new();
        for card in board.cards() {
            if !passes_filters(card, &query) {
                continue;
            }
            let card_id = card.id().clone();
            let presence = self.artifacts.presence(&project_id, card).await?;
            let report = self.reports.load(&project_id, card).await?;
            let review = CardReviewPlannerSnapshot::from_report(&report, presence.review_md);
            let rollout_record = self.rollouts.load(&project_id, card, None).await?;
            let homolog_gate = card.approved_gates().is_approved(HumanGate::HomologDeployValidate);
            let mut rollout =
                CardRolloutPlannerSnapshot::from_record(&rollout_record, homolog_gate);
            let release_md = self.rollouts.release_markdown_present(&project_id, card).await?;
            rollout = rollout.with_release_markdown_on_disk(release_md);
            let mut presence = presence;
            presence.homolog_release_ready = rollout.homolog_promotion_ready();
            let active = self.runs.active_for_card(&project_id, &card_id).await?;
            let active_run = active.as_ref().map(orch_domain::AgentRunSnapshot::status);
            let presence_snapshot = presence;
            let input =
                CardReconciliationInput::new(card, presence_snapshot, active_run, review, rollout);
            let next_activity = CardReconciliationPlanner::plan(input);
            let pending_gate = match &next_activity {
                NextCardActivity::AwaitHumanGate { gate } => Some(*gate),
                _ => None,
            };
            let clarification_count = self
                .artifacts
                .read(&project_id, card, "spec.md")
                .await
                .map_or(0, |spec| count_unresolved_clarifications(&spec));
            let pending_approval_count = flow_rows
                .iter()
                .filter(|row| row.card_id() == &card_id && row.blocks_gate())
                .count() as u32;
            let session_stalled =
                matches!(active_run, Some(AgentRunStatus::Failed | AgentRunStatus::Stopped));
            let signals = NeedsYouSignals {
                pending_approval_count,
                unresolved_clarification_count: clarification_count,
                session_stalled,
                awaiting_human_gate: pending_gate.is_some(),
            };
            let projection = project_board_column(
                card,
                matches!(active_run, Some(AgentRunStatus::Running)),
                signals,
            );
            let journey_steps = project_card_journey_steps(
                card,
                presence_snapshot,
                pending_gate,
                session_stalled || pending_gate.is_some(),
            );
            let label_tokens = resolve_labels(card.label_ids(), &label_groups);
            cards.push(BoardProjectionCard {
                card: card.clone(),
                projection,
                journey_steps,
                pending_approval_count,
                agent_profile_slug: None,
                label_tokens,
            });
        }
        let agent_working_count =
            cards.iter().filter(|c| c.projection.column == BoardColumn::AgentWorking).count()
                as u32;
        let needs_you_count =
            cards.iter().filter(|c| c.projection.column == BoardColumn::NeedsYou).count() as u32;
        let mut column_counts = Vec::new();
        for column in BoardColumn::all_ordered() {
            let count = cards.iter().filter(|c| c.projection.column == *column).count() as u32;
            column_counts.push((*column, count));
        }
        Ok(GetBoardProjectionOutput {
            project_id: query.project_id,
            cards,
            agent_working_count,
            agent_working_limit: AGENT_WIP_LIMIT,
            column_counts,
            needs_you_count,
        })
    }
}

fn passes_filters(card: &orch_domain::Card, query: &GetBoardProjectionQuery) -> bool {
    if let Some(search) = query.search.as_deref() {
        let needle = search.trim().to_lowercase();
        if !needle.is_empty() {
            let hay = format!("{} {}", card.title(), card.id().as_str()).to_lowercase();
            if !hay.contains(&needle) {
                return false;
            }
        }
    }
    if query.ownership.as_deref() == Some("mine") {
        let viewer = query.viewer_handle.as_deref().unwrap_or_default().trim();
        let owner = card.owner_handle().unwrap_or_default();
        if !viewer.is_empty() && owner != viewer {
            return false;
        }
    }
    if let Some(label_id) = query.label_id.as_deref()
        && !card.label_ids().iter().any(|id| id == label_id)
    {
        return false;
    }
    true
}

fn resolve_labels(
    ids: &[String],
    groups: &[orch_domain::LabelGroup],
) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for id in ids {
        for group in groups {
            for label in group.labels() {
                if label.id().as_str() == id {
                    out.push((id.clone(), label.name().to_owned(), label.swatch().to_owned()));
                }
            }
        }
    }
    out
}
