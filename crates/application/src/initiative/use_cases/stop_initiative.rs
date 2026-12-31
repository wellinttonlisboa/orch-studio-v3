//! Stop every agent of an initiative.

use domain::Initiative;

use crate::initiative::InitiativeStudio;
use crate::shared::ports::PortError;

/// Stops every agent. Worktrees and Draft PRs stay.
pub struct StopInitiativeHandler<'a> {
    studio: &'a InitiativeStudio,
}

impl<'a> StopInitiativeHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(studio: &'a InitiativeStudio) -> Self {
        Self { studio }
    }

    /// Stops the initiative.
    pub async fn handle(&self, id: &str) -> Result<Initiative, PortError> {
        let initiative = self.studio.require(id).await?;
        self.studio.stop_runs(&initiative).await?;
        let stopped = initiative.stop().map_err(PortError::rejected)?;
        self.studio.initiatives.save(&stopped).await?;
        self.studio.tell().await;
        Ok(stopped)
    }
}
