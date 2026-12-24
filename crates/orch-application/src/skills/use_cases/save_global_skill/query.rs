//! Query input for saving a global skill.

/// Creates or updates a machine-wide skill.
pub struct SaveGlobalSkillQuery {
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
