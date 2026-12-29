//! Save skill use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use crate::skills::SkillReader;
use domain::{ProjectId, Skill, SkillSlug};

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

/// Saved skill payload.
pub struct SaveSkillOutput {
    /// Persisted skill.
    pub item: Skill,
}

/// Persists a skill document.
pub struct SaveSkillHandler<'a> {
    projects: &'a dyn ProjectRepository,
    skills: SkillReader<'a>,
    clock: &'a dyn Clock,
}

impl<'a> SaveSkillHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        skills: SkillReader<'a>,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, skills, clock }
    }

    /// Validates and saves the skill.
    pub async fn handle(&self, query: SaveSkillQuery) -> Result<SaveSkillOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::missing("project.not_found", ""));
        }
        let slug = SkillSlug::new(query.slug).map_err(PortError::rejected)?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Io("clock out of range".to_owned()))?;
        let item =
            Skill::new(slug, query.name, query.description, query.body_markdown, query.tags, now)
                .map_err(PortError::rejected)?;
        // The one that shows now may be of another tool, or of the computer. What cannot be read
        // has nothing to bring.
        let name = [item.slug().as_str().to_owned()];
        let now = self.skills.picked(&project_id, &name).await.unwrap_or_default();
        let replaces = now.first().and_then(Skill::place);
        self.skills.project.save(&project_id, &item, replaces).await?;
        Ok(SaveSkillOutput { item })
    }
}
