//! Delete global skill use case.

use crate::shared::ports::PortError;
use crate::skills::ports::GlobalSkillRepository;
use orch_domain::SkillSlug;

/// Deletes a global skill by slug.
pub struct DeleteGlobalSkillQuery {
    /// Skill slug.
    pub slug: String,
}

/// Deletes a global skill document.
pub struct DeleteGlobalSkillHandler<'a> {
    repo: &'a dyn GlobalSkillRepository,
}

impl<'a> DeleteGlobalSkillHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn GlobalSkillRepository) -> Self {
        Self { repo }
    }

    /// Removes the skill from the global repository.
    pub async fn handle(&self, query: DeleteGlobalSkillQuery) -> Result<(), PortError> {
        let slug = SkillSlug::new(query.slug).map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.delete(&slug).await
    }
}
