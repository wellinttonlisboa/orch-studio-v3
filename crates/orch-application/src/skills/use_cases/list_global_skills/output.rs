//! Query output for listing global skills.

use orch_domain::Skill;

/// Global skill list result.
pub struct ListGlobalSkillsOutput {
    /// Skills sorted by slug.
    pub items: Vec<Skill>,
}
