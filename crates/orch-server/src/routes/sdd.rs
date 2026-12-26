//! Spec-kit HTTP routes.

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use orch_application::sdd::use_cases::{
    AnalyzeCardSpecsHandler, AnalyzeCardSpecsQuery, ListCardSpecsHandler, ListCardSpecsQuery,
    ReadCardSpecArtifactHandler, ReadCardSpecArtifactQuery, ToggleCardSpecTaskHandler,
    ToggleCardSpecTaskQuery, WriteCardSpecArtifactHandler, WriteCardSpecArtifactQuery,
};
use orch_contracts::sdd::TasksMdSummaryDto;
use orch_contracts::sdd::{
    SpecAnalyzeReportDto, SpecArtifactBodyDto, SpecArtifactEntryDto, ToggleSpecTaskBody,
    ToggleSpecTaskResponseDto,
};

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v3/projects/{id}/cards/{card_id}/specs", get(list_specs))
        .route(
            "/api/v3/projects/{id}/cards/{card_id}/specs/artifact",
            get(read_spec).put(write_spec),
        )
        .route("/api/v3/projects/{id}/cards/{card_id}/specs/tasks/toggle", post(toggle_task))
        .route("/api/v3/projects/{id}/cards/{card_id}/specs/analyze", post(analyze_specs))
}

async fn list_specs(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<Vec<SpecArtifactEntryDto>>, ApiError> {
    let handler = ListCardSpecsHandler::new(state.runtime.boards(), state.runtime.spec_kit_store());
    let out = handler.handle(ListCardSpecsQuery { project_id, card_id }).await?;
    Ok(Json(out.artifacts.into_iter().map(Into::into).collect()))
}

#[derive(serde::Deserialize)]
struct ArtifactQuery {
    path: String,
}

async fn read_spec(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    axum::extract::Query(query): axum::extract::Query<ArtifactQuery>,
) -> Result<Json<SpecArtifactBodyDto>, ApiError> {
    let handler =
        ReadCardSpecArtifactHandler::new(state.runtime.boards(), state.runtime.spec_kit_store());
    let relative_path = query.path;
    let out = handler
        .handle(ReadCardSpecArtifactQuery {
            project_id,
            card_id,
            relative_path: relative_path.clone(),
        })
        .await?;
    Ok(Json(SpecArtifactBodyDto { relative_path, content: out.content }))
}

async fn write_spec(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<SpecArtifactBodyDto>,
) -> Result<(), ApiError> {
    let handler =
        WriteCardSpecArtifactHandler::new(state.runtime.boards(), state.runtime.spec_kit_store());
    handler
        .handle(WriteCardSpecArtifactQuery {
            project_id,
            card_id,
            relative_path: body.relative_path,
            content: body.content,
        })
        .await?;
    Ok(())
}

async fn toggle_task(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<ToggleSpecTaskBody>,
) -> Result<Json<ToggleSpecTaskResponseDto>, ApiError> {
    let handler =
        ToggleCardSpecTaskHandler::new(state.runtime.boards(), state.runtime.spec_kit_store());
    let out = handler
        .handle(ToggleCardSpecTaskQuery { project_id, card_id, line_index: body.line_index })
        .await?;
    Ok(Json(ToggleSpecTaskResponseDto {
        content: out.content,
        summary: TasksMdSummaryDto::from(out.summary),
    }))
}

async fn analyze_specs(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<SpecAnalyzeReportDto>, ApiError> {
    let handler =
        AnalyzeCardSpecsHandler::new(state.runtime.boards(), state.runtime.spec_kit_store());
    let out = handler.handle(AnalyzeCardSpecsQuery { project_id, card_id }).await?;
    Ok(Json(out.report.into()))
}
