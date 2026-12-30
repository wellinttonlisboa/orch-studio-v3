//! Shared contract artifact on the wire.

use domain::SharedContract;
use serde::{Deserialize, Serialize};
use specta::Type;

/// One artifact of the shared contract.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SharedContractDto {
    /// openapi, avro, or types.
    pub kind: String,
    /// Path shown in the viewer.
    pub path: String,
    /// Artifact text.
    pub body: String,
}

impl From<&SharedContract> for SharedContractDto {
    fn from(value: &SharedContract) -> Self {
        Self {
            kind: value.kind().as_str().to_owned(),
            path: value.path().to_owned(),
            body: value.body().to_owned(),
        }
    }
}
