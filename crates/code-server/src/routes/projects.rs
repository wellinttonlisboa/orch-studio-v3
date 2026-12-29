use application::project::use_cases::archive_project::{
    ArchiveProjectCommand, ArchiveProjectHandler,
};
use application::project::use_cases::clone_github_project::{
    CloneGitHubProjectHandler, CloneGitHubProjectQuery,
};
use application::project::use_cases::customize_project::{
    CustomizeProjectCommand, CustomizeProjectHandler,
};
use application::project::use_cases::git_choices::{
    GetGitChoicesHandler, GetGitChoicesQuery, SaveGitChoicesCommand, SaveGitChoicesHandler,
};
use application::project::use_cases::list_projects::{ListProjectsHandler, ListProjectsQuery};
use application::project::use_cases::list_projects_hub::{
    ListProjectsHubHandler, ListProjectsHubQuery, ListProjectsHubSharedDependencies,
};
use application::project::use_cases::move_project::{MoveProjectCommand, MoveProjectHandler};
use application::project::use_cases::register_project::{
    RegisterProjectHandler, RegisterProjectQuery,
};
use application::project::use_cases::remove_project::{RemoveProjectHandler, RemoveProjectQuery};
use application::project::use_cases::set_active_project::{
    SetActiveProjectHandler, SetActiveProjectQuery,
};
use application::project::use_cases::toggle_project_favorite::{
    ToggleProjectFavoriteHandler, ToggleProjectFavoriteQuery,
};
use application::project::use_cases::trust_project_command::{
    TrustProjectCommandCommand, TrustProjectCommandHandler,
};
use application::shared::ports::PortError;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, patch, post, put};
use axum::{Json, Router};
use contracts::project::{
    ArchiveProjectBody, CloneGitHubProjectRequestDto, CloneGitHubProjectResultDto,
    CustomizeProjectBody, GitChoicesDto, GitSettingsDto, MoveProjectBody, ProjectDto,
    ProjectHubEntryDto, ProjectInitResultDto, ToggleProjectFavoriteRequestDto,
    TrustProjectCommandBody,
};
use domain::ProjectIcon;
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects", get(projects).post(register_project))
        .route("/api/hub", get(projects_hub))
        .route("/api/projects/{id}", delete(remove_project))
        .route("/api/projects/{id}/activate", post(activate_project))
        .route("/api/projects/{id}/identity", put(customize))
        .route("/api/projects/{id}/folder", put(move_project))
        .route("/api/projects/{id}/archived", put(archive))
        .route("/api/projects/{id}/favorite", patch(toggle_favorite))
        .route("/api/git-settings", get(general_git).put(save_general_git))
        .route("/api/projects/{id}/git-settings", get(project_git).put(save_project_git))
        .route("/api/projects/{id}/trusted-commands", post(trust_command))
        .route("/api/workspaces/clone", post(clone_github_project))
}

async fn projects_hub(
    State(state): State<AppState>,
) -> Result<Json<Vec<ProjectHubEntryDto>>, ApiError> {
    let handler = ListProjectsHubHandler::new(ListProjectsHubSharedDependencies {
        projects: state.runtime.projects_arc(),
        git_inspector: state.runtime.git_workspace_inspector_arc(),
        config_reader: state.runtime.project_config_reader_arc(),
        boards: state.runtime.boards_arc(),
        agent_runs: state.runtime.agent_run_registry_arc(),
        workspace_inspector: state.runtime.workspace_inspector_arc(),
        environment: state.runtime.environment_arc(),
        agents: state.runtime.agent_store_arc(),
        vault_metadata: state.runtime.secret_metadata_arc(),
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

async fn customize(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Json(body): Json<CustomizeProjectBody>,
) -> Result<Json<ProjectDto>, ApiError> {
    let icon = body.icon.map(ProjectIcon::try_from).transpose().map_err(PortError::rejected)?;
    let command = CustomizeProjectCommand { project_id, display_name: body.display_name, icon };
    let project = CustomizeProjectHandler::new(state.runtime.projects()).handle(command).await?;
    Ok(Json(project.into()))
}

async fn move_project(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Json(MoveProjectBody { path }): Json<MoveProjectBody>,
) -> Result<Json<ProjectDto>, ApiError> {
    let handler = MoveProjectHandler::new(state.runtime.projects(), state.runtime.workspace());
    Ok(Json(handler.handle(MoveProjectCommand { project_id, path }).await?.into()))
}

async fn archive(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Json(ArchiveProjectBody { archived }): Json<ArchiveProjectBody>,
) -> Result<Json<ProjectDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = ArchiveProjectHandler::new(
        runtime.projects(),
        runtime.agent_run_registry(),
        runtime.clock(),
    );
    Ok(Json(handler.handle(ArchiveProjectCommand { project_id, archived }).await?.into()))
}

async fn general_git(State(state): State<AppState>) -> Result<Json<GitSettingsDto>, ApiError> {
    read_git(&state, None).await
}

async fn project_git(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<GitSettingsDto>, ApiError> {
    read_git(&state, Some(id)).await
}

async fn save_general_git(
    State(state): State<AppState>,
    Json(body): Json<GitChoicesDto>,
) -> Result<Json<GitSettingsDto>, ApiError> {
    save_git(&state, None, body).await
}

async fn save_project_git(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<GitChoicesDto>,
) -> Result<Json<GitSettingsDto>, ApiError> {
    save_git(&state, Some(id), body).await
}

async fn read_git(
    state: &AppState,
    project_id: Option<String>,
) -> Result<Json<GitSettingsDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = GetGitChoicesHandler::new(
        runtime.projects(),
        runtime.git_choices(),
        runtime.git_workspace_inspector(),
    );
    Ok(Json(handler.handle(GetGitChoicesQuery { project_id }).await?.into()))
}

async fn save_git(
    state: &AppState,
    project_id: Option<String>,
    body: GitChoicesDto,
) -> Result<Json<GitSettingsDto>, ApiError> {
    SaveGitChoicesHandler::new(state.runtime.projects(), state.runtime.git_choices())
        .handle(SaveGitChoicesCommand {
            project_id: project_id.clone(),
            remote: body.remote,
            base_branch: body.base_branch,
            branch_prefix: body.branch_prefix,
            branch_naming: body.branch_naming,
        })
        .await?;
    read_git(state, project_id).await
}

async fn trust_command(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<TrustProjectCommandBody>,
) -> Result<StatusCode, ApiError> {
    TrustProjectCommandHandler::new(state.runtime.projects(), state.runtime.trusted_commands())
        .handle(TrustProjectCommandCommand { project_id: id, command: body.command })
        .await?;
    Ok(StatusCode::NO_CONTENT)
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
        state.runtime.new_project_defaults(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(CloneGitHubProjectQuery {
            repo: body.repo,
            parent_dir: body.parent_dir,
            display_name: body.display_name,
        })
        .await?;
    Ok(Json(CloneGitHubProjectResultDto {
        project: ProjectDto::from(out.project),
        init_result: out.init_result.map(ProjectInitResultDto::from),
    }))
}
