//! Skill validation failures.

/// Errors raised by skill value objects.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SkillError {
    /// Invalid kebab-case slug.
    #[error("invalid skill slug: {0}")]
    InvalidSlug(String),
    /// Invalid display name.
    #[error("invalid skill name: {0}")]
    InvalidName(String),
}
