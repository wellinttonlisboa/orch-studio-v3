//! [`CreatePairingCodeQuery`].

/// Generates a new pairing challenge.
#[derive(Debug, Clone, Copy, Default)]
pub struct CreatePairingCodeQuery;

/// Pairing codes expire after five minutes.
pub const PAIRING_TTL_MS: i64 = 5 * 60 * 1000;
