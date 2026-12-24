//! Toggle project favorite request DTO.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Optional explicit favorite assignment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ToggleProjectFavoriteRequestDto {
    /// When omitted, the favorite flag toggles.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub favorite: Option<bool>,
}
