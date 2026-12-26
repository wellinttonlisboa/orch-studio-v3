//! Save global skill use case.

use crate::shared::ports::{Clock, PortError};
use crate::skills::ports::GlobalSkillRepository;
use orch_domain::{Skill, SkillSlug};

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

/// Persisted global skill payload.
pub struct SaveGlobalSkillOutput {
    /// Saved skill.
    pub item: Skill,
}

/// Persists a global skill document.
pub struct SaveGlobalSkillHandler<'a> {
    repo: &'a dyn GlobalSkillRepository,
    clock: &'a dyn Clock,
}

impl<'a> SaveGlobalSkillHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn GlobalSkillRepository, clock: &'a dyn Clock) -> Self {
        Self { repo, clock }
    }

    /// Validates and saves the skill.
    pub async fn handle(
        &self,
        query: SaveGlobalSkillQuery,
    ) -> Result<SaveGlobalSkillOutput, PortError> {
        let slug = SkillSlug::new(query.slug).map_err(|e| PortError::Validation(e.to_string()))?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Validation("clock out of range".into()))?;
        let item =
            Skill::new(slug, query.name, query.description, query.body_markdown, query.tags, now)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.save(&item).await?;
        Ok(SaveGlobalSkillOutput { item })
    }
}
