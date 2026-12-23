//! [`DetectedStackDto`].

use orch_domain::DetectedStack;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Detected stack on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DetectedStackDto {
    /// Stable slug.
    pub id: String,
    /// Display label.
    pub label: String,
    /// Marker filename.
    pub marker_file: String,
}

impl From<DetectedStack> for DetectedStackDto {
    fn from(value: DetectedStack) -> Self {
        Self {
            id: value.id().to_owned(),
            label: value.label().to_owned(),
            marker_file: value.marker_file().to_owned(),
        }
    }
}
