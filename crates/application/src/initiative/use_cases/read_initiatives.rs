//! Read every initiative without advancing them.

use domain::Initiative;

use crate::initiative::InitiativeStudio;
use crate::shared::ports::PortError;

/// Reads stored initiatives.
pub struct ReadInitiativesHandler<'a> {
    studio: &'a InitiativeStudio,
}

impl<'a> ReadInitiativesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(studio: &'a InitiativeStudio) -> Self {
        Self { studio }
    }

    /// Lists initiatives.
    pub async fn handle(&self) -> Result<Vec<Initiative>, PortError> {
        self.studio.initiatives.list().await
    }
}
