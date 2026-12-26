//! [`GetBoardProjectionHandler`].

use crate::board::ports::{BoardRepository, LabelGroupRepository};
use crate::board::situation::CardSituationReader;
use crate::shared::ports::PortError;
use orch_domain::{
    BoardColumn, BoardColumnProjection, Card, CardStageView, NeedsYouReason, ProjectId,
};

/// Board projection filters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetBoardProjectionQuery {
    /// Project id.
    pub project_id: String,
    /// `status` or `type`.
    pub group_by: Option<String>,
    /// `mine` or `all`.
    pub ownership: Option<String>,
    /// Case-insensitive title search.
    pub search: Option<String>,
    /// When set, card must include this label id.
    pub label_id: Option<String>,
    /// Developer handle for **mine** filter.
    pub viewer_handle: Option<String>,
}

/// One projected card on the board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardProjectionCard {
    /// Underlying card aggregate.
    pub card: Card,
    /// Derived column projection.
    pub projection: BoardColumnProjection,
    /// Progress through the stages.
    pub stages: Vec<CardStageView>,
    /// Pending flow approvals on this card.
    pub pending_approval_count: u32,
    /// Linked agent profile slug when set.
    pub agent_profile_slug: Option<String>,
    /// Resolved label tokens for chips.
    pub label_tokens: Vec<(String, String, String)>,
}

/// Board projection payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetBoardProjectionOutput {
    /// Project id wire token.
    pub project_id: String,
    /// Projected cards after filters.
    pub cards: Vec<BoardProjectionCard>,
    /// WIP count in **Agents working**.
    pub agent_working_count: u32,
    /// WIP limit for agent column.
    pub agent_working_limit: u32,
    /// Per-column counts keyed by [`BoardColumn`] token.
    pub column_counts: Vec<(BoardColumn, u32)>,
    /// Count in **Needs you**.
    pub needs_you_count: u32,
}

impl BoardProjectionCard {
    /// Needs-you reason token when present.
    #[must_use]
    pub fn needs_you_reason_token(&self) -> Option<&'static str> {
        self.projection.needs_you_reason.map(NeedsYouReason::as_str)
    }
}

const AGENT_WIP_LIMIT: u32 = 2;

/// Builds the five-column Kanban projection.
pub struct GetBoardProjectionHandler<'a> {
    boards: &'a dyn BoardRepository,
    situations: CardSituationReader<'a>,
    labels: &'a dyn LabelGroupRepository,
}

impl<'a> GetBoardProjectionHandler<'a> {
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        situations: CardSituationReader<'a>,
        labels: &'a dyn LabelGroupRepository,
    ) -> Self {
        Self { boards, situations, labels }
    }

    pub async fn handle(
        &self,
        query: GetBoardProjectionQuery,
    ) -> Result<GetBoardProjectionOutput, PortError> {
        let project_id = ProjectId::new(query.project_id.clone())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let situations = self.situations.of_project(&project_id).await?;
        let label_groups = self.labels.list_for_scope(Some(&project_id)).await?;
        let mut cards = Vec::new();
        for card in board.cards().iter().filter(|card| passes_filters(card, &query)) {
            let situation = situations.of(card).await?;
            cards.push(BoardProjectionCard {
                card: card.clone(),
                projection: situation.projection,
                stages: situation.stages,
                pending_approval_count: situation.signals.pending_approval_count,
                agent_profile_slug: None,
                label_tokens: resolve_labels(card.label_ids(), &label_groups),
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
