//! [`GetSkillHandler`].

use super::output::GetSkillOutput;
use super::query::GetSkillQuery;
use crate::shared::ports::PortError;
use crate::skills::ports::SkillRepository;
use orch_domain::{ProjectId, SkillSlug};

/// Loads a single skill.
pub struct GetSkillHandler<'a> {
    repo: &'a dyn SkillRepository,
}

impl<'a> GetSkillHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn SkillRepository) -> Self {
        Self { repo }
    }

    /// Returns the skill when found.
    pub async fn handle(&self, query: GetSkillQuery) -> Result<GetSkillOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let slug = SkillSlug::new(query.slug).map_err(|e| PortError::Validation(e.to_string()))?;
        let item = self
            .repo
            .find_by_slug(&project_id, &slug)
            .await?
            .ok_or_else(|| PortError::Validation("skill not found".into()))?;
        Ok(GetSkillOutput { item })
    }
}
