//! Get global skill use case.

use crate::shared::ports::PortError;
use crate::skills::ports::GlobalSkillRepository;
use orch_domain::{Skill, SkillSlug};

/// Loads one global skill by slug.
pub struct GetGlobalSkillQuery {
    /// Skill slug.
    pub slug: String,
}

/// Single global skill payload.
pub struct GetGlobalSkillOutput {
    /// Loaded skill.
    pub item: Skill,
}

/// Loads a global skill.
pub struct GetGlobalSkillHandler<'a> {
    repo: &'a dyn GlobalSkillRepository,
}

impl<'a> GetGlobalSkillHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn GlobalSkillRepository) -> Self {
        Self { repo }
    }

    /// Returns the skill when found.
    pub async fn handle(
        &self,
        query: GetGlobalSkillQuery,
    ) -> Result<GetGlobalSkillOutput, PortError> {
        let slug = SkillSlug::new(query.slug).map_err(|e| PortError::Validation(e.to_string()))?;
        let item = self
            .repo
            .find_by_slug(&slug)
            .await?
            .ok_or_else(|| PortError::NotFound("skill not found".into()))?;
        Ok(GetGlobalSkillOutput { item })
    }
}
