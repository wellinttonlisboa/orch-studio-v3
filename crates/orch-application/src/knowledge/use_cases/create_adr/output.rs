//! Response payload.

use orch_domain::Adr;
/// Persisted ADR.
/// Result payload.
pub struct CreateAdrOutput {
    /// Created ADR.
    pub item: Adr,
}
