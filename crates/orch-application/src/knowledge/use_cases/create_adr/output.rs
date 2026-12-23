//! Response payload.

use orch_domain::Adr;
/// Persisted ADR.
pub struct CreateAdrOutput {
    /// Created ADR.
    pub item: Adr,
}
