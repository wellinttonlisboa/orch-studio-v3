use axum::extract::{Path, State};
use axum::routing::{delete, get, patch, post};
use axum::{Json, Router};
use orch_application::project::use_cases::clone_github_project::{
    CloneGitHubProjectHandler, CloneGitHubProjectQuery,
};
use orch_application::project::use_cases::list_projects::{ListProjectsHandler, ListProjectsQuery};
use orch_application::project::use_cases::list_projects_hub::{
    ListProjectsHubDependencies, ListProjectsHubHandler, ListProjectsHubQuery,
};
use orch_application::project::use_cases::register_project::{
    RegisterProjectHandler, RegisterProjectQuery,
};
use orch_application::project::use_cases::remove_project::{
    RemoveProjectHandler, RemoveProjectQuery,
};
use orch_application::project::use_cases::set_active_project::{
    SetActiveProjectHandler, SetActiveProjectQuery,
};
use orch_application::project::use_cases::toggle_project_favorite::{
    ToggleProjectFavoriteHandler, ToggleProjectFavoriteQuery,
};
use orch_contracts::project::{
    CloneGitHubProjectRequestDto, CloneGitHubProjectResultDto, ProjectDto, ProjectHubEntryDto,
    ProjectInitResultDto, ToggleProjectFavoriteRequestDto,
};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects", get(projects).post(register_project))
        .route("/api/v3/projects/hub", get(projects_hub))
        .route("/api/projects/{id}", delete(remove_project))
        .route("/api/projects/{id}/activate", post(activate_project))
        .route("/api/projects/{id}/favorite", patch(toggle_favorite))
        .route("/api/v3/projects/clone", post(clone_github_project))
}

async fn projects_hub(
    State(state): State<AppState>,
) -> Result<Json<Vec<ProjectHubEntryDto>>, ApiError> {
    let handler = ListProjectsHubHandler::new(ListProjectsHubDependencies {
        projects: state.runtime.projects(),
        git_inspector: state.runtime.git_workspace_inspector(),
        config_reader: state.runtime.orch_project_config_reader(),
        boards: state.runtime.boards(),
        agent_runs: state.runtime.agent_run_registry(),
        environment: state.runtime.environment(),
        agents: state.runtime.agents(),
        workspace_inspector: state.runtime.workspace_inspector(),
        clock: state.runtime.clock(),
    });
    let out = handler.handle(ListProjectsHubQuery).await?;
    let dtos: Vec<ProjectHubEntryDto> = out.entries.into_iter().map(Into::into).collect();
    Ok(Json(dtos))
}

async fn projects(State(state): State<AppState>) -> Result<Json<Vec<ProjectDto>>, ApiError> {
    let handler = ListProjectsHandler::new(state.runtime.projects());
    let out = handler.handle(ListProjectsQuery).await?;
    let dtos: Vec<ProjectDto> = out.projects.into_iter().map(Into::into).collect();
    Ok(Json(dtos))
}

#[derive(Deserialize)]
struct RegisterProjectBody {
    path: String,
    display_name: Option<String>,
    id: Option<String>,
}

async fn register_project(
    State(state): State<AppState>,
    Json(body): Json<RegisterProjectBody>,
) -> Result<Json<ProjectDto>, ApiError> {
    let handler = RegisterProjectHandler::new(
        state.runtime.projects(),
        state.runtime.workspace(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(RegisterProjectQuery {
            path: body.path,
            display_name: body.display_name,
            id_override: body.id,
        })
        .await?;
    Ok(Json(ProjectDto::from(out.project)))
}

async fn remove_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<(), ApiError> {
    let handler = RemoveProjectHandler::new(state.runtime.projects());
    handler.handle(RemoveProjectQuery { project_id: id }).await?;
    Ok(())
}

async fn activate_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ProjectDto>, ApiError> {
    let handler = SetActiveProjectHandler::new(state.runtime.projects(), state.runtime.clock());
    let out = handler.handle(SetActiveProjectQuery { project_id: id }).await?;
    Ok(Json(ProjectDto::from(out.project)))
}

async fn toggle_favorite(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<ToggleProjectFavoriteRequestDto>,
) -> Result<Json<ProjectDto>, ApiError> {
    let handler = ToggleProjectFavoriteHandler::new(state.runtime.projects());
    let out = handler
        .handle(ToggleProjectFavoriteQuery { project_id: id, favorite: body.favorite })
        .await?;
    Ok(Json(ProjectDto::from(out.project)))
}

async fn clone_github_project(
    State(state): State<AppState>,
    Json(body): Json<CloneGitHubProjectRequestDto>,
) -> Result<Json<CloneGitHubProjectResultDto>, ApiError> {
    let handler = CloneGitHubProjectHandler::new(
        state.runtime.projects(),
        state.runtime.workspace(),
        state.runtime.git_repository_cloner(),
        state.runtime.project_initializer(),
        state.runtime.workspace_inspector(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(CloneGitHubProjectQuery {
            repo: body.repo,
            destination_dir: body.destination_dir,
            display_name: body.display_name,
            initialize_orch: body.initialize_orch,
        })
        .await?;
    Ok(Json(CloneGitHubProjectResultDto {
        project: ProjectDto::from(out.project),
        init_result: out.init_result.map(ProjectInitResultDto::from),
    }))
}
