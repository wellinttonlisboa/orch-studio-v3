//! Get global skill use case.

use crate::shared::ports::PortError;
use crate::skills::ports::GlobalSkillRepository;
use domain::{PluginsOff, Skill, SkillSlug};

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
        let slug = SkillSlug::new(query.slug).map_err(PortError::rejected)?;
        let item = self
            .repo
            .find_by_slug(&slug, &PluginsOff::default())
            .await?
            .ok_or_else(|| PortError::missing("skill.not_found", ""))?;
        Ok(GetGlobalSkillOutput { item })
    }
}
