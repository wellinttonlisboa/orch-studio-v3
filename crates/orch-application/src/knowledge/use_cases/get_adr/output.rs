//! Response payload.

use orch_domain::Adr;
/// Loaded ADR.
pub struct GetAdrOutput {
    /// Requested ADR.
    pub item: Adr,
}
