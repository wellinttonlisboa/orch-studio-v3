//! Cancel an initiative and roll back.

use domain::Initiative;

use crate::initiative::InitiativeStudio;
use crate::shared::ports::PortError;

/// Cancels the initiative. `confirmed` must be true: rollback removes worktrees and branches.
pub struct CancelInitiativeQuery {
    /// Initiative id.
    pub id: String,
    /// Person confirmed the rollback.
    pub confirmed: bool,
}

/// Saga rollback after confirmation.
pub struct CancelInitiativeHandler<'a> {
    studio: &'a InitiativeStudio,
}

impl<'a> CancelInitiativeHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(studio: &'a InitiativeStudio) -> Self {
        Self { studio }
    }

    /// Cancels the initiative.
    pub async fn handle(&self, query: CancelInitiativeQuery) -> Result<Initiative, PortError> {
        if !query.confirmed {
            return Err(PortError::invalid("initiative.confirm_cancel", query.id));
        }
        let initiative = self.studio.require(&query.id).await?;
        self.studio.rollback(&initiative).await?;
        let canceled = initiative.cancel().map_err(PortError::rejected)?;
        self.studio.initiatives.save(&canceled).await?;
        self.studio.tell().await;
        Ok(canceled)
    }
}
