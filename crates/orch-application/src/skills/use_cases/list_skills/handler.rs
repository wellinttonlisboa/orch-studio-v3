//! [`ListSkillsHandler`].

use super::output::ListSkillsOutput;
use super::query::ListSkillsQuery;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::skills::ports::SkillRepository;
use orch_domain::ProjectId;

/// Lists skills for a project.
pub struct ListSkillsHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn SkillRepository,
}

impl<'a> ListSkillsHandler<'a> {
    /// Creates the handler.
    pub const fn new(projects: &'a dyn ProjectRepository, repo: &'a dyn SkillRepository) -> Self {
        Self { projects, repo }
    }

    /// Returns skills after validating the project.
    pub async fn handle(&self, query: ListSkillsQuery) -> Result<ListSkillsOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let mut items = self.repo.list(&project_id).await?;
        items.sort_by(|a, b| a.slug().as_str().cmp(b.slug().as_str()));
        Ok(ListSkillsOutput { items })
    }
}
