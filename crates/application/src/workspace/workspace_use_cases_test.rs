//! Workspace create, list, and membership.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use domain::{DisplayName, Project, ProjectId, ProjectPath, Workspace, WorkspaceId};

use super::ports::WorkspaceCatalog;
use super::use_cases::{
    CreateWorkspaceHandler, CreateWorkspaceQuery, ListWorkspacesHandler, UpdateWorkspaceHandler,
    UpdateWorkspaceQuery,
};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

struct MemoryCatalog {
    items: Mutex<Vec<Workspace>>,
}

#[async_trait]
impl WorkspaceCatalog for MemoryCatalog {
    async fn list(&self) -> Result<Vec<Workspace>, PortError> {
        Ok(self.items.lock().expect("catalog").clone())
    }

    async fn find(&self, id: &WorkspaceId) -> Result<Option<Workspace>, PortError> {
        Ok(self.items.lock().expect("catalog").iter().find(|own| own.id() == id).cloned())
    }

    async fn save(&self, workspace: &Workspace) -> Result<(), PortError> {
        let mut items = self.items.lock().expect("catalog");
        items.retain(|own| own.id() != workspace.id());
        items.push(workspace.clone());
        Ok(())
    }

    async fn remove(&self, id: &WorkspaceId) -> Result<(), PortError> {
        self.items.lock().expect("catalog").retain(|own| own.id() != id);
        Ok(())
    }
}

struct MemoryProjects {
    items: Vec<Project>,
}

#[async_trait]
impl ProjectRepository for MemoryProjects {
    async fn list(&self) -> Result<Vec<Project>, PortError> {
        Ok(self.items.clone())
    }

    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, PortError> {
        Ok(self.items.iter().find(|own| own.id() == id).cloned())
    }

    async fn save(&self, _project: &Project) -> Result<(), PortError> {
        Ok(())
    }

    async fn remove(&self, _id: &ProjectId) -> Result<(), PortError> {
        Ok(())
    }
}

fn project(id: &str) -> Project {
    Project::with_default_catalog(
        ProjectId::new(id).expect("id"),
        DisplayName::new(id).expect("name"),
        ProjectPath::new(format!("/tmp/{id}")).expect("path"),
    )
    .expect("project")
}

#[tokio::test]
async fn create_list_and_update_membership() {
    let catalog = Arc::new(MemoryCatalog { items: Mutex::new(Vec::new()) });
    let projects = Arc::new(MemoryProjects {
        items: vec![project("sansys-shared"), project("sansys-pay"), project("sansys-agency")],
    });
    let created = CreateWorkspaceHandler::new(catalog.clone(), projects.clone())
        .handle(CreateWorkspaceQuery {
            name: "Sansys".into(),
            id: String::new(),
            project_ids: vec!["sansys-shared".into(), "sansys-pay".into()],
        })
        .await
        .expect("create");
    assert_eq!(created.id().as_str(), "sansys");
    let listed = ListWorkspacesHandler::new(catalog.clone()).handle().await.expect("list");
    assert_eq!(listed.len(), 1);
    let updated = UpdateWorkspaceHandler::new(catalog, projects)
        .handle(UpdateWorkspaceQuery {
            id: "sansys".into(),
            name: String::new(),
            project_ids: vec![
                "sansys-shared".into(),
                "sansys-pay".into(),
                "sansys-agency".into(),
            ],
        })
        .await
        .expect("update");
    assert_eq!(updated.project_ids().len(), 3);
}
