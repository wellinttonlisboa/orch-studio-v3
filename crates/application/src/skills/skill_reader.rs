//! [`SkillReader`].

use domain::{PluginsOff, ProjectId, Skill, SkillSlug};

use crate::shared::ports::PortError;
use crate::skills::ports::{GlobalSkillRepository, SkillRepository};

/// Code of a run refused because a skill of its agent was deleted.
const NOT_FOUND: &str = "agent.skill_not_found";

/// Code of a run refused because the project turned off the plugin that brings the skill.
const PLUGIN_OFF: &str = "agent.skill_plugin_off";

/// Reads skills by name: one of the project replaces the one of the computer.
#[derive(Clone, Copy)]
pub struct SkillReader<'a> {
    /// Skills of the project.
    pub project: &'a dyn SkillRepository,
    /// Skills of this computer.
    pub global: &'a dyn GlobalSkillRepository,
}

impl SkillReader<'_> {
    /// The skills picked for an agent, in the order they were picked.
    pub async fn picked(
        &self,
        project_id: &ProjectId,
        names: &[String],
    ) -> Result<Vec<Skill>, PortError> {
        let mut skills = Vec::with_capacity(names.len());
        for name in names {
            let slug = SkillSlug::new(name.clone()).map_err(PortError::rejected)?;
            let Some(skill) = self.find(project_id, &slug).await? else {
                let elsewhere = self.global.find_by_slug(&slug, &PluginsOff::default()).await?;
                let code = if elsewhere.is_some() { PLUGIN_OFF } else { NOT_FOUND };
                return Err(PortError::Refused { code, subject: name.clone() });
            };
            skills.push(skill);
        }
        Ok(skills)
    }

    /// The skill that a project sees with this name.
    pub async fn find(
        &self,
        project_id: &ProjectId,
        slug: &SkillSlug,
    ) -> Result<Option<Skill>, PortError> {
        if let Some(skill) = self.project.find_by_slug(project_id, slug).await? {
            return Ok(Some(skill));
        }
        let off = self.project.plugins_off(project_id).await?;
        self.global.find_by_slug(slug, &off).await
    }
}
