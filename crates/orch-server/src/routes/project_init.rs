use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use orch_application::project::use_cases::analyze_project::{
    AnalyzeProjectHandler, AnalyzeProjectQuery,
};
use orch_application::project::use_cases::initialize_project::{
    InitializeProjectHandler, InitializeProjectQuery,
};
use orch_contracts::project::{
    AnalyzeProjectRequestDto, InitProjectRequestDto, ProjectAnalysisDto, ProjectInitResultDto,
};

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v3/projects/analyze", post(analyze_project))
        .route("/api/v3/projects/init", post(init_project))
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
        state.runtime.clock(),
    );
    let out = handler
        .handle(InitializeProjectQuery {
            path: body.path,
            display_name: body.display_name,
            init_git: body.init_git,
        })
        .await?;
    Ok(Json(ProjectInitResultDto::from(out)))
}
