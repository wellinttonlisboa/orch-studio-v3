//! [`CreatePairingCodeOutput`].

use orch_domain::PairingChallenge;

/// Active pairing challenge for display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatePairingCodeOutput {
    /// Short-lived challenge.
    pub challenge: PairingChallenge,
}
