//! Query input for loading a global skill.

/// Loads one global skill by slug.
pub struct GetGlobalSkillQuery {
    /// Skill slug.
    pub slug: String,
}
