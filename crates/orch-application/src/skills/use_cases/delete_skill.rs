//! Delete skill use case.

use crate::shared::ports::PortError;
use crate::skills::ports::SkillRepository;
use orch_domain::{ProjectId, SkillSlug};

/// Deletes a project skill.
pub struct DeleteSkillQuery {
    /// Registered project id.
    pub project_id: String,
    /// Skill slug.
    pub slug: String,
}

/// Deletes a skill document.
pub struct DeleteSkillHandler<'a> {
    repo: &'a dyn SkillRepository,
}

impl<'a> DeleteSkillHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn SkillRepository) -> Self {
        Self { repo }
    }

    /// Removes the skill from the repository.
    pub async fn handle(&self, query: DeleteSkillQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let slug = SkillSlug::new(query.slug).map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.delete(&project_id, &slug).await
    }
}
