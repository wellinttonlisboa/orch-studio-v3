//! List initiatives.

use domain::Initiative;

use crate::initiative::InitiativeStudio;
use crate::shared::ports::PortError;

/// Lists initiatives and advances running ones.
pub struct ListInitiativesHandler<'a> {
    studio: &'a InitiativeStudio,
}

impl<'a> ListInitiativesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(studio: &'a InitiativeStudio) -> Self {
        Self { studio }
    }

    /// Lists initiatives.
    pub async fn handle(&self) -> Result<Vec<Initiative>, PortError> {
        let listed = self.studio.initiatives.list().await?;
        let mut next = Vec::new();
        for initiative in listed {
            next.push(self.studio.advance(initiative).await?);
        }
        Ok(next)
    }
}
