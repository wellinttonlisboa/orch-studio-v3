//! [`MemoryChoicesDto`].

use application::knowledge::use_cases::GetMemoryChoicesOutput;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Choices about the memory. A missing one follows the next level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MemoryChoicesDto {
    /// Whether agents are reminded of what is known about the project.
    pub remember: Option<bool>,
    /// What happens to what they learn: `ask`, `always`, or `never`.
    pub learn: Option<String>,
}

/// Choices of a level, and what comes out of them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MemorySettingsDto {
    /// What was chosen there.
    pub own: MemoryChoicesDto,
    /// With the general choices below.
    pub remembers: bool,
    /// With the general choices below.
    pub learns: String,
}

impl From<GetMemoryChoicesOutput> for MemorySettingsDto {
    fn from(value: GetMemoryChoicesOutput) -> Self {
        let learn = value.own.learn.map(|own| own.as_str().to_owned());
        let own = MemoryChoicesDto { remember: value.own.remember, learn };
        Self { own, remembers: value.remembers, learns: value.learns.as_str().to_owned() }
    }
}
