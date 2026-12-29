//! [`SkillOriginDto`].

use domain::SkillOrigin;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Whose folder a skill is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum SkillOriginDto {
    /// Of the app.
    CodeStudio,
    /// Of Claude Code.
    ClaudeCode,
    /// Shared by many tools.
    Agents,
    /// Of Codex.
    Codex,
}

impl From<SkillOrigin> for SkillOriginDto {
    fn from(value: SkillOrigin) -> Self {
        match value {
            SkillOrigin::CodeStudio => Self::CodeStudio,
            SkillOrigin::ClaudeCode => Self::ClaudeCode,
            SkillOrigin::Agents => Self::Agents,
            SkillOrigin::Codex => Self::Codex,
        }
    }
}
