//! Query input for deleting a skill.

/// Deletes a project skill.
pub struct DeleteSkillQuery {
    /// Registered project id.
    pub project_id: String,
    /// Skill slug.
    pub slug: String,
}
