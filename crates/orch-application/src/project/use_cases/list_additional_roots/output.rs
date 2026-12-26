//! Query input for the use case.
use orch_domain::AdditionalRoot;

/// All additional roots configured on the project.
pub struct ListAdditionalRootsOutput {
    /// Roots.
    pub roots: Vec<AdditionalRoot>,
}
