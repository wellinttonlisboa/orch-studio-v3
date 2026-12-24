//! [`UpdateCardRolloutValidationHandler`].

use orch_domain::{
    CardId, ProjectId, RolloutValidationItem, ValidationCheckKind, ValidationCheckStatus,
};

use super::output::UpdateCardRolloutValidationOutput;
use super::query::UpdateCardRolloutValidationQuery;
use crate::board::ports::{BoardRepository, CardRolloutStore};
use crate::shared::ports::PortError;

pub struct UpdateCardRolloutValidationHandler<'a> {
    boards: &'a dyn BoardRepository,
    rollouts: &'a dyn CardRolloutStore,
}

impl<'a> UpdateCardRolloutValidationHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository, rollouts: &'a dyn CardRolloutStore) -> Self {
        Self { boards, rollouts }
    }

    pub async fn handle(
        &self,
        query: UpdateCardRolloutValidationQuery,
    ) -> Result<UpdateCardRolloutValidationOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let status = ValidationCheckStatus::from_str_token(&query.status).ok_or_else(|| {
            PortError::Validation(format!("invalid validation status: {}", query.status))
        })?;
        let board = self.boards.load(&project_id).await?;
        let card = board
            .card(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let mut record = self.rollouts.load(&project_id, card, None).await?;
        if let Some(id) = query.validation_id {
            let item = record
                .validations_mut()
                .iter_mut()
                .find(|row| row.id() == id)
                .ok_or_else(|| PortError::Validation("validation row not found".to_owned()))?;
            item.apply_status(status, query.evidence_note);
        } else {
            let kind = query
                .kind
                .as_deref()
                .and_then(ValidationCheckKind::from_str_token)
                .unwrap_or(ValidationCheckKind::Criterion);
            let code = query.code.unwrap_or_else(|| "CUSTOM".to_owned());
            let label = query.label.unwrap_or_else(|| "Custom validation".to_owned());
            let id = format!("custom-{}", record.validations().len() + 1);
            let mut item = RolloutValidationItem::new(id, kind, code, label);
            item.apply_status(status, query.evidence_note);
            record.validations_mut().push(item);
        }
        self.rollouts.save(&project_id, card, &record).await?;
        Ok(UpdateCardRolloutValidationOutput { record })
    }
}
