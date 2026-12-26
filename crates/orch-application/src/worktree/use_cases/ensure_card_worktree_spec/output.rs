//! Output.
#![allow(missing_docs)]

use orch_domain::CardWorktreeSpec;

/// Lazy spec result.
pub struct EnsureCardWorktreeSpecOutput {
    /// Use-case field `spec`.
    pub spec: CardWorktreeSpec,
}
