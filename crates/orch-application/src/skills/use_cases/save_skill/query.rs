//! Query input for saving a skill.

/// Creates or updates a project skill.
pub struct SaveSkillQuery {
    /// Registered project id.
    pub project_id: String,
    /// Skill slug.
    pub slug: String,
    /// Display name.
    pub name: String,
    /// Short description.
    pub description: String,
    /// Markdown body.
    pub body_markdown: String,
    /// Tags.
    pub tags: Vec<String>,
}
