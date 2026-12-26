//! Slice DTO.
#![allow(missing_docs)]
use orch_domain::AdditionalRoot;

pub struct AddAdditionalRootOutput {
    /// Use-case field `root`.
    pub root: AdditionalRoot,
}
