//! [`ContractCheck`].

use super::ContractCheckKind;

/// Result of one contract check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractCheck {
    kind: ContractCheckKind,
    passed: bool,
    detail: String,
}

impl ContractCheck {
    /// Records a check.
    #[must_use]
    pub fn new(kind: ContractCheckKind, passed: bool, detail: impl Into<String>) -> Self {
        Self { kind, passed, detail: detail.into() }
    }

    /// Kind.
    #[must_use]
    pub const fn kind(&self) -> ContractCheckKind {
        self.kind
    }

    /// Whether the check passed.
    #[must_use]
    pub const fn passed(&self) -> bool {
        self.passed
    }

    /// Short detail, such as a schema name.
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

/// Whether every check passed.
#[must_use]
pub fn checks_passed(checks: &[ContractCheck]) -> bool {
    !checks.is_empty() && checks.iter().all(ContractCheck::passed)
}
