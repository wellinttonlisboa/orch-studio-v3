//! Output.
#![allow(missing_docs)]

use orch_domain::CardWorktreeSpec;

pub struct GetCardWorktreeSpecOutput {
    /// Use-case field `spec`.
    pub spec: Option<CardWorktreeSpec>,
}
