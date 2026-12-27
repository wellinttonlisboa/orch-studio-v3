//! [`BringCardBranchHandler`].

use super::get_card_merge_request::CardMergeRequestQuery;
use crate::merge_request::services::CardBranches;
use crate::shared::ports::PortError;

/// Joins what somebody sent to the branch of a card with what is here.
pub struct BringCardBranchHandler<'a> {
    branches: CardBranches<'a>,
}

impl<'a> BringCardBranchHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(branches: CardBranches<'a>) -> Self {
        Self { branches }
    }

    /// Runs the use case.
    pub async fn handle(&self, query: CardMergeRequestQuery) -> Result<(), PortError> {
        let own = self.branches.find(&query.project_id, &query.card_id).await?;
        self.branches.ensure_quiet(&own).await?;
        let remote = &own.repository.remote;
        self.branches.host.git.bring(own.open_folder()?, remote, own.spec.branch_name()).await
    }
}
