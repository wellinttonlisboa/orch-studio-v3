//! [`SkillReader`].

use domain::{ProjectId, Skill, SkillSlug};

use crate::shared::ports::PortError;
use crate::skills::ports::{GlobalSkillRepository, SkillRepository};

/// Code of a run refused because a skill of its agent was deleted.
const NOT_FOUND: &str = "agent.skill_not_found";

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
            let skill = match self.project.find_by_slug(project_id, &slug).await? {
                Some(skill) => Some(skill),
                None => self.global.find_by_slug(&slug).await?,
            };
            skills.push(
                skill
                    .ok_or_else(|| PortError::Refused { code: NOT_FOUND, subject: name.clone() })?,
            );
        }
        Ok(skills)
    }
}
