//! Mark the linked changeset reviewed.

use domain::Initiative;

use crate::initiative::InitiativeStudio;
use crate::shared::ports::PortError;

/// Marks the initiative done after the person reviewed the Draft PRs.
pub struct ReviewInitiativeChangesetHandler<'a> {
    studio: &'a InitiativeStudio,
}

impl<'a> ReviewInitiativeChangesetHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(studio: &'a InitiativeStudio) -> Self {
        Self { studio }
    }

    /// Marks the changeset reviewed. Nothing merges.
    pub async fn handle(&self, id: &str) -> Result<Initiative, PortError> {
        let initiative = self.studio.advance(self.studio.require(id).await?).await?;
        let done = initiative.mark_done().map_err(PortError::rejected)?;
        self.studio.initiatives.save(&done).await?;
        self.studio.tell().await;
        Ok(done)
    }
}
