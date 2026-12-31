//! Read one initiative without advancing it.

use domain::Initiative;

use crate::initiative::InitiativeStudio;
use crate::shared::ports::PortError;

/// Reads one initiative as it is stored.
pub struct ReadInitiativeHandler<'a> {
    studio: &'a InitiativeStudio,
}

impl<'a> ReadInitiativeHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(studio: &'a InitiativeStudio) -> Self {
        Self { studio }
    }

    /// Loads the initiative.
    pub async fn handle(&self, id: &str) -> Result<Initiative, PortError> {
        self.studio.require(id).await
    }
}
