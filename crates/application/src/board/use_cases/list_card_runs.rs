//! Runs of a card that ended.

use crate::board::AgentRunSummary;
use crate::board::ports::AgentRunHistory;
use crate::shared::ports::PortError;
use domain::{CardId, ProjectId};

/// Which card.
pub struct ListCardRunsQuery {
    pub project_id: String,
    pub card_id: String,
}

/// Newest first.
pub struct ListCardRunsOutput {
    pub runs: Vec<AgentRunSummary>,
}

/// Lists the last runs of a card.
pub struct ListCardRunsHandler<'a> {
    history: &'a dyn AgentRunHistory,
}

impl<'a> ListCardRunsHandler<'a> {
    #[must_use]
    pub const fn new(history: &'a dyn AgentRunHistory) -> Self {
        Self { history }
    }

    pub async fn handle(&self, query: ListCardRunsQuery) -> Result<ListCardRunsOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        Ok(ListCardRunsOutput { runs: self.history.list_for_card(&project_id, &card_id).await? })
    }
}
