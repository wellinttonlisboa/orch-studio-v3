//! Query output for a skill.

use orch_domain::Skill;

/// Single skill payload.
pub struct GetSkillOutput {
    /// Loaded skill.
    pub item: Skill,
}
