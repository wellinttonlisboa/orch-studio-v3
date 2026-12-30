//! Request changes to the contract.

use domain::Initiative;

use crate::initiative::InitiativeStudio;
use crate::shared::ports::PortError;

/// Sends the contract back to the planning agent.
pub struct RequestInitiativeChangesQuery {
    /// Initiative id.
    pub id: String,
    /// Feedback. Required.
    pub feedback: String,
}

/// Requests changes. No child card starts.
pub struct RequestInitiativeChangesHandler<'a> {
    studio: &'a InitiativeStudio,
}

impl<'a> RequestInitiativeChangesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(studio: &'a InitiativeStudio) -> Self {
        Self { studio }
    }

    /// Requests changes and drafts again.
    pub async fn handle(
        &self,
        query: RequestInitiativeChangesQuery,
    ) -> Result<Initiative, PortError> {
        let initiative = self.studio.require(&query.id).await?;
        let planning = initiative.request_changes(query.feedback).map_err(PortError::rejected)?;
        self.studio.initiatives.save(&planning).await?;
        self.studio.draft_contract(planning).await
    }
}
