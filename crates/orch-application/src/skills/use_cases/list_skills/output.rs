//! Query output for listing skills.

use orch_domain::Skill;

/// Skill list result.
pub struct ListSkillsOutput {
    /// Skills sorted by slug.
    pub items: Vec<Skill>,
}
