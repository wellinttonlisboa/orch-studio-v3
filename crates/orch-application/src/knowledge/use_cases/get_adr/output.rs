//! Response payload.

use orch_domain::Adr;
/// Loaded ADR.
/// Result payload.
pub struct GetAdrOutput {
    /// Requested ADR.
    pub item: Adr,
}
