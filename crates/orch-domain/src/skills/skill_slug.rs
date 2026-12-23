//! [`SkillSlug`] kebab-case identifier.

use super::error::SkillError;

const MAX_LEN: usize = 64;

/// Validated project skill directory name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SkillSlug(String);

impl SkillSlug {
    /// Validates kebab-case slug rules.
    pub fn new(raw: impl Into<String>) -> Result<Self, SkillError> {
        let value = raw.into();
        if value.is_empty() || value.len() > MAX_LEN {
            return Err(SkillError::InvalidSlug(value));
        }
        if value.contains("..") || value.contains('/') || value.contains('\\') {
            return Err(SkillError::InvalidSlug(value));
        }
        let mut parts = value.split('-');
        let Some(first) = parts.next() else {
            return Err(SkillError::InvalidSlug(value));
        };
        if first.is_empty() || !first.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        {
            return Err(SkillError::InvalidSlug(value));
        }
        for part in parts {
            if part.is_empty()
                || !part.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            {
                return Err(SkillError::InvalidSlug(value));
            }
        }
        Ok(Self(value))
    }

    /// Borrow slug text.
    #[must_use]
    /// Returns `as_str`.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_kebab_case() {
        assert!(SkillSlug::new("my-skill-1").is_ok());
    }

    #[test]
    fn rejects_path_tokens() {
        assert!(SkillSlug::new("../x").is_err());
        assert!(SkillSlug::new("bad_slug").is_err());
    }
}
