//! Contract check on the wire.

use domain::ContractCheck;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Result of one contract check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ContractCheckDto {
    /// Check token.
    pub kind: String,
    /// Whether it passed.
    pub passed: bool,
    /// Short detail.
    pub detail: String,
}

impl From<&ContractCheck> for ContractCheckDto {
    fn from(value: &ContractCheck) -> Self {
        Self {
            kind: value.kind().as_str().to_owned(),
            passed: value.passed(),
            detail: value.detail().to_owned(),
        }
    }
}
