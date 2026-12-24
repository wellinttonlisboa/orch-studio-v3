//! Tests for [`super::handler::GetSkillHandler`].

use orch_domain::{DisplayName, Project, ProjectId, ProjectPath};

use super::handler::GetSkillHandler;
use super::query::GetSkillQuery;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::skills::ports::{GlobalSkillRepository, SkillRepository};

struct EmptyProjects;

#[async_trait::async_trait]
impl ProjectRepository for EmptyProjects {
    async fn list(&self) -> Result<Vec<Project>, PortError> {
        Ok(vec![])
    }

    async fn find_by_id(&self, _id: &ProjectId) -> Result<Option<Project>, PortError> {
        Ok(None)
    }

    async fn save(&self, _project: &Project) -> Result<(), PortError> {
        Ok(())
    }

    async fn remove(&self, _id: &ProjectId) -> Result<(), PortError> {
        Ok(())
    }
}

struct EmptySkills;

struct EmptyGlobalSkills;

#[async_trait::async_trait]
impl GlobalSkillRepository for EmptyGlobalSkills {
    async fn list(&self) -> Result<Vec<orch_domain::Skill>, PortError> {
        Ok(vec![])
    }

    async fn find_by_slug(
        &self,
        _slug: &orch_domain::SkillSlug,
    ) -> Result<Option<orch_domain::Skill>, PortError> {
        Ok(None)
    }

    async fn save(&self, _skill: &orch_domain::Skill) -> Result<(), PortError> {
        Ok(())
    }

    async fn delete(&self, _slug: &orch_domain::SkillSlug) -> Result<(), PortError> {
        Ok(())
    }
}

#[async_trait::async_trait]
impl SkillRepository for EmptySkills {
    async fn list(&self, _project_id: &ProjectId) -> Result<Vec<orch_domain::Skill>, PortError> {
        Ok(vec![])
    }

    async fn find_by_slug(
        &self,
        _project_id: &ProjectId,
        _slug: &orch_domain::SkillSlug,
    ) -> Result<Option<orch_domain::Skill>, PortError> {
        Ok(None)
    }

    async fn save(
        &self,
        _project_id: &ProjectId,
        _skill: &orch_domain::Skill,
    ) -> Result<(), PortError> {
        Ok(())
    }

    async fn delete(
        &self,
        _project_id: &ProjectId,
        _slug: &orch_domain::SkillSlug,
    ) -> Result<(), PortError> {
        Ok(())
    }
}

struct OneProject(Project);

#[async_trait::async_trait]
impl ProjectRepository for OneProject {
    async fn list(&self) -> Result<Vec<Project>, PortError> {
        Ok(vec![self.0.clone()])
    }

    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, PortError> {
        Ok((id == self.0.id()).then(|| self.0.clone()))
    }

    async fn save(&self, _project: &Project) -> Result<(), PortError> {
        Ok(())
    }

    async fn remove(&self, _id: &ProjectId) -> Result<(), PortError> {
        Ok(())
    }
}

#[tokio::test]
async fn missing_project_returns_not_found() {
    let handler = GetSkillHandler::new(&EmptyProjects, &EmptySkills, &EmptyGlobalSkills);
    let result =
        handler.handle(GetSkillQuery { project_id: "missing".into(), slug: "demo".into() }).await;
    assert!(matches!(result, Err(PortError::NotFound(_))));
}

#[tokio::test]
async fn missing_skill_returns_not_found() {
    let project = Project::with_default_catalog(
        ProjectId::new("proj").expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new("/tmp/p").expect("path"),
    )
    .expect("project");
    let projects = OneProject(project);
    let handler = GetSkillHandler::new(&projects, &EmptySkills, &EmptyGlobalSkills);
    let result = handler
        .handle(GetSkillQuery { project_id: "proj".into(), slug: "missing-skill".into() })
        .await;
    assert!(matches!(result, Err(PortError::NotFound(_))));
}
