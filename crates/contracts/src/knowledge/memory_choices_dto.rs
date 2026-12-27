//! [`MemoryChoicesDto`].

use application::knowledge::use_cases::GetMemoryChoicesOutput;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Choices about the memory. A missing one follows the next level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MemoryChoicesDto {
    /// Whether agents are reminded of what is known about the project.
    pub remember: Option<bool>,
}

/// Choices of a level, and what comes out of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MemorySettingsDto {
    /// What was chosen there.
    pub own: MemoryChoicesDto,
    /// With the general choices below.
    pub remembers: bool,
}

impl From<GetMemoryChoicesOutput> for MemorySettingsDto {
    fn from(value: GetMemoryChoicesOutput) -> Self {
        let own = MemoryChoicesDto { remember: value.own.remember };
        Self { own, remembers: value.remembers }
    }
}
