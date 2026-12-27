//! Skill validation failures.

/// Errors raised by skill value objects.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SkillError {
    /// Invalid kebab-case slug.
    #[error("request.invalid_id: {0}")]
    InvalidSlug(String),
    /// Invalid display name.
    #[error("request.invalid_name")]
    InvalidName(String),
}
