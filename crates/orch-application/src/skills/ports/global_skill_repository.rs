//! Outbound port for global skills under `~/.orch-v3/skills`.

use async_trait::async_trait;
use orch_domain::{Skill, SkillSlug};

use crate::shared::ports::PortError;

/// File-backed skill store in the user home orch directory.
#[async_trait]
pub trait GlobalSkillRepository: Send + Sync {
    /// Lists all global skills (empty when store missing).
    async fn list(&self) -> Result<Vec<Skill>, PortError>;

    /// Loads one skill by slug.
    async fn find_by_slug(&self, slug: &SkillSlug) -> Result<Option<Skill>, PortError>;

    /// Creates or updates a skill.
    async fn save(&self, skill: &Skill) -> Result<(), PortError>;

    /// Deletes a skill when present.
    async fn delete(&self, slug: &SkillSlug) -> Result<(), PortError>;
}
