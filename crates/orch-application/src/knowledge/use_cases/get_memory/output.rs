//! Response payload.

use orch_domain::ProjectMemory;
/// Loaded memory.
/// Result payload.
pub struct GetMemoryOutput {
    /// Requested memory.
    pub item: ProjectMemory,
}
