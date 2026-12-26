//! Vault backend status wire type.

use orch_domain::VaultBackendKind;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Active vault storage backend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct VaultStatusDto {
    /// Backend kind token.
    pub backend_kind: String,
}

impl From<VaultBackendKind> for VaultStatusDto {
    fn from(value: VaultBackendKind) -> Self {
        Self { backend_kind: value.as_str().to_owned() }
    }
}
