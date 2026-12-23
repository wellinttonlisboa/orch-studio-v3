//! Response payload.

use orch_domain::Card;

/// Newly created card.
pub struct CreateCardOutput {
    pub card: Card,
}
