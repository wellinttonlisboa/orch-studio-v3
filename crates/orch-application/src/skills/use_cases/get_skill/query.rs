//! Query input for loading a skill.

/// Loads one skill by slug.
pub struct GetSkillQuery {
    /// Registered project id.
    pub project_id: String,
    /// Skill slug.
    pub slug: String,
}
