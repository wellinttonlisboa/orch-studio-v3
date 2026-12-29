//! Outbound port for project skills.

use async_trait::async_trait;
use domain::{PluginsOff, ProjectId, Skill, SkillCatalog, SkillPlace, SkillSlug};

use crate::shared::ports::PortError;

/// Skills in `.code/skills`, and in the folders of other tools.
#[async_trait]
pub trait SkillRepository: Send + Sync {
    /// Every skill, the ones of other tools too. One that cannot be read is told apart.
    async fn list(&self, project_id: &ProjectId) -> Result<SkillCatalog, PortError>;

    /// Loads one skill by slug: the one of the app before the ones of other tools.
    async fn find_by_slug(
        &self,
        project_id: &ProjectId,
        slug: &SkillSlug,
    ) -> Result<Option<Skill>, PortError>;

    /// Plugins that the project turns off.
    async fn plugins_off(&self, project_id: &ProjectId) -> Result<PluginsOff, PortError>;

    /// Creates or updates a skill of the app. The folders of other tools never change. A new one
    /// brings the scripts and references of the one at `replaces`.
    async fn save(
        &self,
        project_id: &ProjectId,
        skill: &Skill,
        replaces: Option<&SkillPlace>,
    ) -> Result<(), PortError>;

    /// Deletes a skill of the app. `false` when it has none with this name.
    async fn delete(&self, project_id: &ProjectId, slug: &SkillSlug) -> Result<bool, PortError>;
}
