//! Query input for the use case.
use orch_domain::AdditionalRoot;

/// Persisted additional root after registration.
pub struct AddAdditionalRootOutput {
    /// Root.
    pub root: AdditionalRoot,
}
