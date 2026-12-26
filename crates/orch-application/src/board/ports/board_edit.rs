//! [`BoardEdit`].

use async_trait::async_trait;
use orch_domain::Board;

use crate::shared::ports::PortError;

/// Exclusive change of one board: nobody else can change it until this value is saved or dropped.
///
/// Dropping it without saving leaves the stored board as it was.
#[async_trait]
pub trait BoardEdit: Send {
    /// The board as stored when the edit began, plus the changes made so far.
    fn board_mut(&mut self) -> &mut Board;

    /// Stores the changes and lets the next edit begin.
    async fn save(self: Box<Self>) -> Result<(), PortError>;
}
