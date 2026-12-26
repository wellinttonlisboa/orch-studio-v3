//! Slice DTO.
#![allow(missing_docs)]
use orch_domain::AdditionalRoot;

pub struct ListAdditionalRootsOutput {
    /// Use-case field `roots`.
    pub roots: Vec<AdditionalRoot>,
}
