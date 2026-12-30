//! Approve the shared contract.

use domain::Initiative;

use crate::initiative::InitiativeStudio;
use crate::shared::ports::PortError;

/// Approves the contract and starts child cards.
pub struct ApproveInitiativeContractHandler<'a> {
    studio: &'a InitiativeStudio,
}

impl<'a> ApproveInitiativeContractHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(studio: &'a InitiativeStudio) -> Self {
        Self { studio }
    }

    /// Approves the contract.
    pub async fn handle(&self, id: &str) -> Result<Initiative, PortError> {
        let initiative = self.studio.require(id).await?;
        let approved = initiative
            .approve_contract(self.studio.clock.unix_millis())
            .map_err(PortError::rejected)?;
        self.studio.initiatives.save(&approved).await?;
        self.studio.start_coding(approved).await
    }
}
