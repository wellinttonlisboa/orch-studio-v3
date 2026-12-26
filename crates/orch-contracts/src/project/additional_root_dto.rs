//! Transport DTO for an additional workspace root.

use orch_domain::AdditionalRoot;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// Additional workspace root on the wire.
pub struct AdditionalRootDto {
    /// Stable root identifier.
    pub id: String,
    /// Human-readable label in the UI.
    pub label: String,
    /// Absolute filesystem path.
    pub path: String,
    /// Whether the root is read-only for agents.
    pub read_only: bool,
    /// Overlay mode (`none`, `copy`, etc.).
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
