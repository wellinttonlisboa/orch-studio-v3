//! Response payload.

use orch_domain::ProjectMemory;

/// Memories for the project.
/// Result payload.
pub struct ListMemoriesOutput {
    /// Memory list.
    pub items: Vec<ProjectMemory>,
}
