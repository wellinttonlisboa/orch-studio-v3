use application::project::use_cases::analyze_project::{
    AnalyzeProjectHandler, AnalyzeProjectQuery,
};
use application::project::use_cases::initialize_project::{
    InitializeProjectHandler, InitializeProjectQuery,
};
use application::project::use_cases::new_project_defaults::{
    GetNewProjectDefaultsHandler, SaveNewProjectDefaultsHandler,
};
use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use contracts::project::{
    AnalyzeProjectRequestDto, InitProjectRequestDto, NewProjectDefaultsDto, ProjectAnalysisDto,
    ProjectInitResultDto,
};

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/workspaces/analyze", post(analyze_project))
        .route("/api/workspaces/init", post(init_project))
        .route("/api/workspaces/defaults", get(new_project_defaults).put(save_new_project_defaults))
}

async fn analyze_project(
    State(state): State<AppState>,
    Json(body): Json<AnalyzeProjectRequestDto>,
) -> Result<Json<ProjectAnalysisDto>, ApiError> {
    let handler = AnalyzeProjectHandler::new(
        state.runtime.workspace_inspector(),
        state.runtime.agents(),
        state.runtime.git_workspace_inspector(),
    );
    let out = handler.handle(AnalyzeProjectQuery { path: body.path }).await?;
    Ok(Json(ProjectAnalysisDto::from(out)))
}

async fn init_project(
    State(state): State<AppState>,
    Json(body): Json<InitProjectRequestDto>,
) -> Result<Json<ProjectInitResultDto>, ApiError> {
    let handler = InitializeProjectHandler::new(
        state.runtime.projects(),
        state.runtime.workspace(),
        state.runtime.project_initializer(),
        state.runtime.new_project_defaults(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(InitializeProjectQuery {
            path: body.path,
            display_name: body.display_name,
            init_git: None,
        })
        .await?;
    Ok(Json(ProjectInitResultDto::from(out)))
}

async fn new_project_defaults(
    State(state): State<AppState>,
) -> Result<Json<NewProjectDefaultsDto>, ApiError> {
    let handler = GetNewProjectDefaultsHandler::new(state.runtime.new_project_defaults());
    Ok(Json(handler.handle().await?.into()))
}

async fn save_new_project_defaults(
    State(state): State<AppState>,
    Json(body): Json<NewProjectDefaultsDto>,
) -> Result<Json<NewProjectDefaultsDto>, ApiError> {
    let handler = SaveNewProjectDefaultsHandler::new(state.runtime.new_project_defaults());
    handler.handle(body.into()).await?;
    new_project_defaults(State(state)).await
}
