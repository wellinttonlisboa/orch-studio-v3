//! Response payload.

use orch_domain::ProjectMemory;

/// Memories for the project.
pub struct ListMemoriesOutput {
    /// Memory list.
    pub items: Vec<ProjectMemory>,
}
