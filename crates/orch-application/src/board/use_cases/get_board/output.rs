//! Response payload.

use orch_domain::Board;

/// Loaded board aggregate.
pub struct GetBoardOutput {
    pub board: Board,
}
