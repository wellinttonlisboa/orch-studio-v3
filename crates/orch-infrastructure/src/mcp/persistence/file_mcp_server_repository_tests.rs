//! [`FileMcpServerRepository`] persistence tests.

use std::sync::Arc;

use orch_application::mcp::ports::McpServerRepository;
use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{
    DisplayName, McpServerConfig, McpServerId, McpServerScope, McpTransport, Project, ProjectId,
    ProjectPath,
};

use super::file_mcp_server_repository::FileMcpServerRepository;

struct SingleProjectRepo {
    project: Project,
}

#[async_trait::async_trait]
impl ProjectRepository for SingleProjectRepo {
    async fn list(&self) -> Result<Vec<Project>, PortError> {
        Ok(vec![self.project.clone()])
    }

    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, PortError> {
        Ok((id == self.project.id()).then(|| self.project.clone()))
    }

    async fn save(&self, _project: &Project) -> Result<(), PortError> {
        Ok(())
    }

    async fn remove(&self, _id: &ProjectId) -> Result<(), PortError> {
        Ok(())
    }
}

#[tokio::test]
async fn roundtrips_project_server_row() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path().join("proj");
    std::fs::create_dir_all(&root).expect("mkdir");
    let project_id = ProjectId::new("demo").expect("id");

    let projects = Arc::new(SingleProjectRepo {
        project: Project::new(
            project_id.clone(),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(root.to_string_lossy().into_owned()).expect("path"),
        )
        .expect("project"),
    }) as Arc<dyn ProjectRepository>;
    let repo = FileMcpServerRepository::new(projects);
    let scope = McpServerScope::Project(project_id);

    let server = McpServerConfig::new(
        McpServerId::new("local").expect("id"),
        "Local",
        scope.clone(),
        McpTransport::Stdio {
            command: "echo".into(),
            args: vec!["hi".into()],
            env: vec![],
        },
        true,
    )
    .expect("config");

    repo.save(&server).await.expect("save");
    let listed = repo.list(&scope).await.expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id().as_str(), "local");
}