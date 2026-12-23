//! Response payload.

use orch_domain::ProjectMemory;
/// Persisted memory.
/// Result payload.
pub struct CreateMemoryOutput {
    /// Created memory.
    pub item: ProjectMemory,
}
