//! List skills use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::skills::ports::{GlobalSkillRepository, SkillRepository};
use domain::{ProjectId, Skill, SkillCatalog};
use std::collections::BTreeMap;

/// Lists project skills.
pub struct ListSkillsQuery {
    /// Registered project id.
    pub project_id: String,
}

/// Lists skills for a project.
pub struct ListSkillsHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn SkillRepository,
    global_repo: &'a dyn GlobalSkillRepository,
}

impl<'a> ListSkillsHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn SkillRepository,
        global_repo: &'a dyn GlobalSkillRepository,
    ) -> Self {
        Self { projects, repo, global_repo }
    }

    /// Returns merged global and project skills, sorted by slug (project wins on slug collision).
    pub async fn handle(&self, query: ListSkillsQuery) -> Result<SkillCatalog, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::missing("project.not_found", ""));
        }
        let off = self.repo.plugins_off(&project_id).await?;
        let global = self.global_repo.list(&off).await?;
        let own = self.repo.list(&project_id).await?;
        let both = global.skills.into_iter().chain(own.skills);
        let by_slug: BTreeMap<String, Skill> =
            both.map(|skill| (skill.slug().as_str().to_owned(), skill)).collect();
        Ok(SkillCatalog {
            skills: by_slug.into_values().collect(),
            unreadable: own.unreadable.into_iter().chain(global.unreadable).collect(),
        })
    }
}
