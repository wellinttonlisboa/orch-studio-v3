//! [`ListCardVerificationRunsHandler`].

use crate::shared::ports::PortError;
use crate::verification::ports::VerificationRunRepository;
use orch_domain::{CardId, CardStage, ProjectId, VerificationRun};

/// Filters for listing verification runs on a card.
pub struct ListCardVerificationRunsQuery {
    /// Owning project id token.
    pub project_id: String,
    /// Target card id token.
    pub card_id: String,
    /// Optional journey stage filter token.
    pub stage: Option<String>,
}

/// Verification runs for a card.
pub struct ListCardVerificationRunsOutput {
    /// Matching run records.
    pub runs: Vec<VerificationRun>,
}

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
                CardStage::from_work_token(raw)
                    .ok_or_else(|| PortError::Validation(format!("invalid stage: {raw}")))
            })
            .transpose()?;
        let runs = self.runs.list_for_card(&project_id, &card_id, stage).await?;
        Ok(ListCardVerificationRunsOutput { runs })
    }
}
