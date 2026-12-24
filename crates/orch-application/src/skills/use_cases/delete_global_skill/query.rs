//! Query input for deleting a global skill.

/// Deletes a global skill by slug.
pub struct DeleteGlobalSkillQuery {
    /// Skill slug.
    pub slug: String,
}
