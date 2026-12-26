#![allow(missing_docs)]
//! [`GetCardWorktreeSpecHandler`].

use orch_domain::{CardId, ProjectId};

use super::output::GetCardWorktreeSpecOutput;
use super::query::GetCardWorktreeSpecQuery;
use crate::shared::ports::PortError;
use crate::worktree::ports::CardWorktreeSpecRepository;

/// `GetCardWorktreeSpecHandler` application handler.
pub struct GetCardWorktreeSpecHandler<'a> {
    specs: &'a dyn CardWorktreeSpecRepository,
}

impl<'a> GetCardWorktreeSpecHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(specs: &'a dyn CardWorktreeSpecRepository) -> Self {
        Self { specs }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: GetCardWorktreeSpecQuery,
    ) -> Result<GetCardWorktreeSpecOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let spec = self.specs.find_by_card(&project_id, &card_id).await?;
        Ok(GetCardWorktreeSpecOutput { spec })
    }
}
