//! Get skill use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::skills::ports::{GlobalSkillRepository, SkillRepository};
use orch_domain::{ProjectId, Skill, SkillSlug};

/// Loads one skill by slug.
pub struct GetSkillQuery {
    /// Registered project id.
    pub project_id: String,
    /// Skill slug.
    pub slug: String,
}

/// Single skill payload.
pub struct GetSkillOutput {
    /// Loaded skill.
    pub item: Skill,
}

/// Loads a single skill.
pub struct GetSkillHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn SkillRepository,
    global_repo: &'a dyn GlobalSkillRepository,
}

impl<'a> GetSkillHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn SkillRepository,
        global_repo: &'a dyn GlobalSkillRepository,
    ) -> Self {
        Self { projects, repo, global_repo }
    }

    /// Returns the skill when found in the project store or global fallback.
    pub async fn handle(&self, query: GetSkillQuery) -> Result<GetSkillOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::NotFound("project not found".into()));
        }
        let slug = SkillSlug::new(query.slug).map_err(|e| PortError::Validation(e.to_string()))?;
        if let Some(item) = self.repo.find_by_slug(&project_id, &slug).await? {
            return Ok(GetSkillOutput { item });
        }
        let item = self
            .global_repo
            .find_by_slug(&slug)
            .await?
            .ok_or_else(|| PortError::NotFound("skill not found".into()))?;
        Ok(GetSkillOutput { item })
    }
}

#[cfg(test)]
#[path = "get_skill_test.rs"]
mod handler_test;
