//! [`GetCardJourneyHandler`].

use orch_domain::{CardId, ProjectId};

use super::output::GetCardJourneyOutput;
use super::query::GetCardJourneyQuery;
use crate::board::ports::BoardRepository;
use crate::board::situation::CardSituationReader;
use crate::shared::ports::PortError;

/// Progress of a card through its stages.
pub struct GetCardJourneyHandler<'a> {
    boards: &'a dyn BoardRepository,
    situations: CardSituationReader<'a>,
}

impl<'a> GetCardJourneyHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository, situations: CardSituationReader<'a>) -> Self {
        Self { boards, situations }
    }

    pub async fn handle(
        &self,
        query: GetCardJourneyQuery,
    ) -> Result<GetCardJourneyOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let card = board
            .card(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let situation = self.situations.of_project(&project_id).await?.of(card).await?;
        Ok(GetCardJourneyOutput {
            card: card.clone(),
            projection: situation.projection,
            stages: situation.stages,
            pending_gate: situation.pending_gate,
            next_activity: situation.next_activity,
        })
    }
}
