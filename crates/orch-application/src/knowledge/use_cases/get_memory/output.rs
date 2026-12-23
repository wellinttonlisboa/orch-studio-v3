//! Response payload.

use orch_domain::ProjectMemory;
/// Loaded memory.
pub struct GetMemoryOutput {
    /// Requested memory.
    pub item: ProjectMemory,
}
