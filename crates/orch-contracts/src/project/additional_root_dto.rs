#![allow(missing_docs)]
use orch_domain::AdditionalRoot;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AdditionalRootDto {
    /// Wire field.
    pub id: String,
    /// Wire field.
    pub label: String,
    /// Wire field.
    pub path: String,
    /// Wire field.
    pub read_only: bool,
    /// Wire field.
    pub overlay_mode: String,
}

impl From<AdditionalRoot> for AdditionalRootDto {
    fn from(value: AdditionalRoot) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            label: value.label().to_owned(),
            path: value.path().to_owned(),
            read_only: value.read_only(),
            overlay_mode: value.overlay_mode().as_str().to_owned(),
        }
    }
}
