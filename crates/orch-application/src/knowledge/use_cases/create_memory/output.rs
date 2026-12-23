//! Response payload.

use orch_domain::ProjectMemory;
/// Persisted memory.
pub struct CreateMemoryOutput {
    /// Created memory.
    pub item: ProjectMemory,
}
