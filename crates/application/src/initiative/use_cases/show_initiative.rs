//! Show one initiative.

use domain::Initiative;

use crate::initiative::InitiativeStudio;
use crate::shared::ports::PortError;

/// Shows one initiative and advances it when it is running.
pub struct ShowInitiativeHandler<'a> {
    studio: &'a InitiativeStudio,
}

impl<'a> ShowInitiativeHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(studio: &'a InitiativeStudio) -> Self {
        Self { studio }
    }

    /// Loads the initiative.
    pub async fn handle(&self, id: &str) -> Result<Initiative, PortError> {
        let initiative = self.studio.require(id).await?;
        self.studio.advance(initiative).await
    }
}
