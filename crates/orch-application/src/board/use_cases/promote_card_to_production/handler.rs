//! [`PromoteCardToProductionHandler`].

use orch_domain::{CardId, ProjectId};

use super::output::PromoteCardToProductionOutput;
use super::query::PromoteCardToProductionQuery;
use crate::board::ports::{BoardRepository, CardRolloutStore};
use crate::shared::ports::PortError;

/// Code of a promotion refused because the card is not in release.
const NOT_IN_RELEASE: &str = "card.not_in_release";
/// Code of a promotion refused because homologation is not deployed or not fully validated.
const NOT_VALIDATED: &str = "card.homolog_not_validated";

/// Takes a card from homologation to production.
pub struct PromoteCardToProductionHandler<'a> {
    boards: &'a dyn BoardRepository,
    rollouts: &'a dyn CardRolloutStore,
}

impl<'a> PromoteCardToProductionHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository, rollouts: &'a dyn CardRolloutStore) -> Self {
        Self { boards, rollouts }
    }

    pub async fn handle(
        &self,
        query: PromoteCardToProductionQuery,
    ) -> Result<PromoteCardToProductionOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let record = self.rollouts.load(&project_id, card, None).await?;
        if !record.homolog_promotion_ready() {
            let subject = card.title().to_owned();
            return Err(PortError::Refused { code: NOT_VALIDATED, subject });
        }
        if card.promote_to_production().is_err() {
            return Err(PortError::Refused {
                code: NOT_IN_RELEASE,
                subject: card.title().to_owned(),
            });
        }
        self.rollouts.save(&project_id, card, &record).await?;
        let saved = card.clone();
        edit.save().await?;
        Ok(PromoteCardToProductionOutput { card: saved, record })
    }
}
