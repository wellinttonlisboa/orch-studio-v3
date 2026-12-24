//! Query output for saving a global skill.

use orch_domain::Skill;

/// Persisted global skill payload.
pub struct SaveGlobalSkillOutput {
    /// Saved skill.
    pub item: Skill,
}
