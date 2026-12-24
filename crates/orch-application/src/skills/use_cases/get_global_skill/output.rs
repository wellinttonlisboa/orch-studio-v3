//! Query output for a global skill.

use orch_domain::Skill;

/// Single global skill payload.
pub struct GetGlobalSkillOutput {
    /// Loaded skill.
    pub item: Skill,
}
