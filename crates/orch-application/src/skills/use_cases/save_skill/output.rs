//! Query output for a saved skill.

use orch_domain::Skill;

/// Saved skill payload.
pub struct SaveSkillOutput {
    /// Persisted skill.
    pub item: Skill,
}
