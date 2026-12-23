//! Response payload.

use orch_domain::Board;

/// Loaded board aggregate.
/// Result payload.
pub struct GetBoardOutput {
    pub board: Board,
}
