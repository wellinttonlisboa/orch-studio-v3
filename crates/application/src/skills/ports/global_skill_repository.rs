//! Outbound port for the skills of this computer.

use async_trait::async_trait;
use domain::{PluginsOff, Skill, SkillCatalog, SkillPlace, SkillSlug};

use crate::shared::ports::PortError;

/// Skills in the configuration folder of the app, and in the folders of other tools.
#[async_trait]
pub trait GlobalSkillRepository: Send + Sync {
    /// Every skill, the ones of other tools too, but not of the plugins that are `off`. One that
    /// cannot be read is told apart.
    async fn list(&self, off: &PluginsOff) -> Result<SkillCatalog, PortError>;

    /// Loads one skill by slug: the one of the app before the ones of other tools. The plugins
    /// that are `off` bring none.
    async fn find_by_slug(
        &self,
        slug: &SkillSlug,
        off: &PluginsOff,
    ) -> Result<Option<Skill>, PortError>;

    /// Creates or updates a skill of the app. The folders of other tools never change. A new one
    /// brings the scripts and references of the one at `replaces`.
    async fn save(&self, skill: &Skill, replaces: Option<&SkillPlace>) -> Result<(), PortError>;

    /// Deletes a skill of the app. `false` when it has none with this name.
    async fn delete(&self, slug: &SkillSlug) -> Result<bool, PortError>;
}
