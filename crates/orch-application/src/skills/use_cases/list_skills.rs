//! List skills use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::skills::ports::{GlobalSkillRepository, SkillRepository};
use orch_domain::{ProjectId, Skill};
use std::collections::BTreeMap;

/// Lists project skills.
pub struct ListSkillsQuery {
    /// Registered project id.
    pub project_id: String,
}

/// Skill list result.
pub struct ListSkillsOutput {
    /// Skills sorted by slug.
    pub items: Vec<Skill>,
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

    /// Returns merged global and project skills (project wins on slug collision).
    pub async fn handle(&self, query: ListSkillsQuery) -> Result<ListSkillsOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::NotFound("project not found".into()));
        }
        let mut by_slug: BTreeMap<String, Skill> = BTreeMap::new();
        for skill in self.global_repo.list().await? {
            by_slug.insert(skill.slug().as_str().to_owned(), skill);
        }
        for skill in self.repo.list(&project_id).await? {
            by_slug.insert(skill.slug().as_str().to_owned(), skill);
        }
        let mut items: Vec<Skill> = by_slug.into_values().collect();
        items.sort_by(|a, b| a.slug().as_str().cmp(b.slug().as_str()));
        Ok(ListSkillsOutput { items })
    }
}
