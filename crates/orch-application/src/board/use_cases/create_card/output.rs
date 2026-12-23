//! Response payload.

use orch_domain::Card;

/// Newly created card.
/// Result payload.
pub struct CreateCardOutput {
    pub card: Card,
}
