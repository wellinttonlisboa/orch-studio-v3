//! Handler for listing card spec artifacts.

use orch_domain::{CardId, ProjectId};

use super::output::ListCardSpecsOutput;
use super::query::ListCardSpecsQuery;
use crate::board::ports::BoardRepository;
use crate::sdd::ports::SpecKitStore;
use crate::shared::ports::PortError;

/// Lists spec-kit files for a card.
pub struct ListCardSpecsHandler<'a> {
    boards: &'a dyn BoardRepository,
    specs: &'a dyn SpecKitStore,
}

impl<'a> ListCardSpecsHandler<'a> {
    /// Constructs the handler.
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository, specs: &'a dyn SpecKitStore) -> Self {
        Self { boards, specs }
    }

    /// Runs the query.
    pub async fn handle(
        &self,
        query: ListCardSpecsQuery,
    ) -> Result<ListCardSpecsOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let card = board
            .card(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let artifacts = self.specs.list_artifacts(&project_id, card).await?;
        Ok(ListCardSpecsOutput { artifacts })
    }
}
