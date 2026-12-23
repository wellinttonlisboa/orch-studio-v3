//! Outbound port for project skills.

use async_trait::async_trait;
use orch_domain::{ProjectId, Skill, SkillSlug};

use crate::shared::ports::PortError;

/// File-backed skill store under `.orch-v3/skills`.
#[async_trait]
pub trait SkillRepository: Send + Sync {
    /// Lists all skills for a project (empty when store missing).
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<Skill>, PortError>;

    /// Loads one skill by slug.
    async fn find_by_slug(
        &self,
        project_id: &ProjectId,
        slug: &SkillSlug,
    ) -> Result<Option<Skill>, PortError>;

    /// Creates or updates a skill.
    async fn save(&self, project_id: &ProjectId, skill: &Skill) -> Result<(), PortError>;

    /// Deletes a skill when present.
    async fn delete(&self, project_id: &ProjectId, slug: &SkillSlug) -> Result<(), PortError>;
}
