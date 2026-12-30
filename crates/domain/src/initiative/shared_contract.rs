//! [`SharedContract`].

use super::ContractKind;

/// One artifact of the shared contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedContract {
    kind: ContractKind,
    path: String,
    body: String,
}

impl SharedContract {
    /// Creates an artifact.
    #[must_use]
    pub fn new(kind: ContractKind, path: impl Into<String>, body: impl Into<String>) -> Self {
        Self { kind, path: path.into(), body: body.into() }
    }

    /// Kind.
    #[must_use]
    pub const fn kind(&self) -> ContractKind {
        self.kind
    }

    /// Path shown in the contract viewer.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Artifact text.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }
}
