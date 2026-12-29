//! Save global skill use case.

use crate::shared::ports::{Clock, PortError};
use crate::skills::ports::GlobalSkillRepository;
use domain::{PluginsOff, Skill, SkillSlug};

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
        let slug = SkillSlug::new(query.slug).map_err(PortError::rejected)?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Io("clock out of range".to_owned()))?;
        let item =
            Skill::new(slug, query.name, query.description, query.body_markdown, query.tags, now)
                .map_err(PortError::rejected)?
                .of_computer();
        // What cannot be read has nothing to bring.
        let now = self.repo.find_by_slug(item.slug(), &PluginsOff::default()).await.ok().flatten();
        self.repo.save(&item, now.as_ref().and_then(Skill::place)).await?;
        Ok(SaveGlobalSkillOutput { item })
    }
}
