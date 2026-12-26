//! [`ListCardVerificationRunsHandler`].

use orch_domain::{CardId, CardJourneyStep, ProjectId};

use super::output::ListCardVerificationRunsOutput;
use super::query::ListCardVerificationRunsQuery;
use crate::shared::ports::PortError;
use crate::verification::ports::VerificationRunRepository;

/// Lists verification runs for a card.
pub struct ListCardVerificationRunsHandler<'a> {
    runs: &'a dyn VerificationRunRepository,
}

impl<'a> ListCardVerificationRunsHandler<'a> {
    /// Creates a handler backed by `runs`.
    #[must_use]
    pub const fn new(runs: &'a dyn VerificationRunRepository) -> Self {
        Self { runs }
    }

    /// Returns runs matching the query filters.
    pub async fn handle(
        &self,
        query: ListCardVerificationRunsQuery,
    ) -> Result<ListCardVerificationRunsOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let stage = query
            .stage
            .as_deref()
            .map(|raw| {
                CardJourneyStep::from_str_token(raw)
                    .ok_or_else(|| PortError::Validation(format!("invalid journey step: {raw}")))
            })
            .transpose()?;
        let runs = self.runs.list_for_card(&project_id, &card_id, stage).await?;
        Ok(ListCardVerificationRunsOutput { runs })
    }
}
