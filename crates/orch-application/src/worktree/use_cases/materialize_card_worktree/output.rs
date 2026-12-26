//! Output.
#![allow(missing_docs)]

use orch_domain::CardWorktreeSpec;

pub struct MaterializeCardWorktreeOutput {
    /// Use-case field `spec`.
    pub spec: CardWorktreeSpec,
}
