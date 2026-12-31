//! [`CloseCardTerminalsHandler`].

use domain::{CardId, ProjectId, TerminalPlace};

use crate::shared::ports::PortError;
use crate::terminal::ports::Terminals;

/// Which card's terminals to stop.
pub struct CloseCardTerminalsQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
}

/// Stops every terminal of a card worktree when the card tab closes.
pub struct CloseCardTerminalsHandler<'a> {
    terminals: &'a dyn Terminals,
}

impl<'a> CloseCardTerminalsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(terminals: &'a dyn Terminals) -> Self {
        Self { terminals }
    }

    /// Closes the ones that belong to the card.
    pub async fn handle(&self, query: CloseCardTerminalsQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let place = TerminalPlace::Card(project_id, card_id);
        for own in self.terminals.list().await? {
            if own.session.place == place {
                self.terminals.close(&own.session.id).await?;
            }
        }
        Ok(())
    }
}
