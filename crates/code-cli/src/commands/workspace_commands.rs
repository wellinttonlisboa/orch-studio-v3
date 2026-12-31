//! `cs workspace` handlers.

use application::workspace::use_cases::{
    CreateWorkspaceHandler, CreateWorkspaceQuery, ListWorkspacesHandler, ShowWorkspaceHandler,
    UpdateWorkspaceHandler, UpdateWorkspaceQuery,
};
use bootstrap::Runtime;
use contracts::workspace::WorkspaceDto;

use crate::texts::{fail, text};

pub async fn run_create(rt: &Runtime, name: String, id: String, projects: Vec<String>, json: bool) {
    let handler = CreateWorkspaceHandler::new(rt.workspaces_arc(), rt.projects_arc());
    match handler.handle(CreateWorkspaceQuery { name, id, project_ids: projects }).await {
        Ok(workspace) => print_workspace(&workspace, json),
        Err(error) => fail(error),
    }
}

pub async fn run_list(rt: &Runtime, json: bool) {
    let handler = ListWorkspacesHandler::new(rt.workspaces_arc());
    match handler.handle().await {
        Ok(workspaces) => {
            if json {
                let dto: Vec<_> = workspaces.iter().map(WorkspaceDto::from).collect();
                println!("{}", serde_json::to_string(&dto).unwrap_or_default());
            } else {
                for workspace in workspaces {
                    println!("{} {}", workspace.id().as_str(), workspace.name());
                }
            }
        }
        Err(error) => fail(error),
    }
}

pub async fn run_show(rt: &Runtime, id: String, json: bool) {
    let handler = ShowWorkspaceHandler::new(rt.workspaces_arc());
    match handler.handle(&id).await {
        Ok(workspace) => print_workspace(&workspace, json),
        Err(error) => fail(error),
    }
}

pub async fn run_update(rt: &Runtime, id: String, name: String, projects: Vec<String>, json: bool) {
    let handler = UpdateWorkspaceHandler::new(rt.workspaces_arc(), rt.projects_arc());
    match handler.handle(UpdateWorkspaceQuery { id, name, project_ids: projects }).await {
        Ok(workspace) => print_workspace(&workspace, json),
        Err(error) => fail(error),
    }
}

fn print_workspace(workspace: &domain::Workspace, json: bool) {
    if json {
        println!("{}", serde_json::to_string(&WorkspaceDto::from(workspace)).unwrap_or_default());
    } else {
        println!("{}", text("workspace.saved", workspace.name()));
    }
}
