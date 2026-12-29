//! Delete skill use case.

use crate::shared::ports::PortError;
use crate::skills::ports::SkillRepository;
use domain::{ProjectId, SkillSlug};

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
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let slug = SkillSlug::new(query.slug).map_err(PortError::rejected)?;
        // The one that shows may be of the computer or of another tool, which stay as they are.
        if !self.repo.delete(&project_id, &slug).await? {
            return Err(PortError::missing("skill.not_here", slug.as_str()));
        }
        Ok(())
    }
}
