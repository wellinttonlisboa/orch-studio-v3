//! Card artifact read/write bodies.

use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CardArtifactDto {
    pub relative_path: String,
    pub content: String,
}
