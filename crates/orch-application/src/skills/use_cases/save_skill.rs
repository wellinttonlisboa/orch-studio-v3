//! Save skill use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use crate::skills::ports::SkillRepository;
use orch_domain::{ProjectId, Skill, SkillSlug};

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
    repo: &'a dyn SkillRepository,
    clock: &'a dyn Clock,
}

impl<'a> SaveSkillHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn SkillRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, repo, clock }
    }

    /// Validates and saves the skill.
    pub async fn handle(&self, query: SaveSkillQuery) -> Result<SaveSkillOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::NotFound("project not found".into()));
        }
        let slug = SkillSlug::new(query.slug).map_err(|e| PortError::Validation(e.to_string()))?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Validation("clock out of range".into()))?;
        let item =
            Skill::new(slug, query.name, query.description, query.body_markdown, query.tags, now)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.save(&project_id, &item).await?;
        Ok(SaveSkillOutput { item })
    }
}
