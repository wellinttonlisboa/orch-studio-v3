//! Output after unsticking a card agent run.

use orch_domain::Card;

/// Updated card after unsticking.
pub struct UnstickCardAgentRunOutput {
    /// Card row after status recovery.
    pub card: Card,
}
