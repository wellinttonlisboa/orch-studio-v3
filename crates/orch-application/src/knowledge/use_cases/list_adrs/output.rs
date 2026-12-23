//! Response payload.

use orch_domain::Adr;
/// ADRs for the project.
/// Result payload.
pub struct ListAdrsOutput {
    /// ADR list.
    pub items: Vec<Adr>,
}
