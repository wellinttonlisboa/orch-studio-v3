//! [`MemoryInputDto`].

use serde::{Deserialize, Serialize};
use specta::Type;

/// A memory as a person writes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MemoryInputDto {
    /// `team` or `person`.
    pub owner: String,
    /// `decision`, `how_to`, `caution`, or `fact`.
    pub kind: String,
    /// What it says.
    pub text: String,
}
