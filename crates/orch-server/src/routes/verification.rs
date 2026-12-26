use axum::extract::{Path, Query, State};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use orch_application::shared::ports::PortError;
use orch_application::verification::use_cases::{
    DeleteVerificationGateHandler, DeleteVerificationGateQuery, ListCardVerificationRunsHandler,
    ListCardVerificationRunsQuery, ListVerificationGatesHandler, ListVerificationGatesQuery,
    RunVerificationGateHandler, RunVerificationGateQuery, UpsertVerificationGateHandler,
    UpsertVerificationGateQuery,
};
use orch_contracts::verification::{
    UpsertVerificationGateBody, VerificationGateDto, VerificationRunDto,
};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v3/projects/{id}/verification-gates", get(list_gates).put(upsert_gate))
        .route("/api/v3/projects/{id}/verification-gates/{gate_id}", delete(delete_gate))
        .route(
            "/api/v3/projects/{id}/board/cards/{card_id}/verification-gates/{gate_id}/run",
            post(run_gate),
        )
        .route("/api/v3/projects/{id}/board/cards/{card_id}/verification-runs", get(list_runs))
}

#[derive(Deserialize)]
struct ListGatesQuery {
    stage: Option<String>,
}

async fn list_gates(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<ListGatesQuery>,
) -> Result<Json<Vec<VerificationGateDto>>, ApiError> {
    let handler = ListVerificationGatesHandler::new(state.runtime.verification_gates());
    let out =
        handler.handle(ListVerificationGatesQuery { project_id: id, stage: query.stage }).await?;
    Ok(Json(out.gates.iter().map(VerificationGateDto::from).collect()))
}

async fn upsert_gate(
    State(state): State<AppState>,
    Path(path_project_id): Path<String>,
    Json(body): Json<UpsertVerificationGateBody>,
) -> Result<Json<VerificationGateDto>, ApiError> {
    if body.project_id != path_project_id {
        return Err(ApiError::from(PortError::Validation("project_id does not match path".into())));
    }
    let handler = UpsertVerificationGateHandler::new(state.runtime.verification_gates());
    let gate_id = body.id.clone();
    handler
        .handle(UpsertVerificationGateQuery {
            id: body.id,
            project_id: body.project_id.clone(),
            stage: body.stage.clone(),
            name: body.name,
            command: body.command,
            max_attempts: body.max_attempts,
            no_progress_window: body.no_progress_window,
            timeout_secs: body.timeout_secs,
            enabled: body.enabled,
            blocking: body.blocking,
            rubric_criteria: body.rubric_criteria,
        })
        .await?;
    let listed = ListVerificationGatesHandler::new(state.runtime.verification_gates())
        .handle(ListVerificationGatesQuery { project_id: body.project_id, stage: Some(body.stage) })
        .await?;
    let gate = listed
        .gates
        .into_iter()
        .find(|g| g.id().as_str() == gate_id)
        .ok_or_else(|| ApiError::from(PortValidation("gate upsert mismatch".into())))?;
    Ok(Json(VerificationGateDto::from(&gate)))
}

async fn delete_gate(
    State(state): State<AppState>,
    Path((id, gate_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    let handler = DeleteVerificationGateHandler::new(state.runtime.verification_gates());
    handler.handle(DeleteVerificationGateQuery { project_id: id, gate_id }).await?;
    Ok(())
}

async fn run_gate(
    State(state): State<AppState>,
    Path((id, card_id, gate_id)): Path<(String, String, String)>,
) -> Result<Json<VerificationRunDto>, ApiError> {
    let handler = RunVerificationGateHandler::new(
        state.runtime.verification_gates(),
        state.runtime.verification_runs(),
        state.runtime.verification_runner(),
        orch_application::journal::use_cases::record_journal_entry::JournalWriteDeps::new(
            state.runtime.journal_entries(),
            state.runtime.usage_privacy_settings(),
            state.runtime.vault_secret_redaction(),
        ),
        state.runtime.projects(),
        state.runtime.worktrees(),
        state.runtime.clock(),
    );
    let out = handler.handle(RunVerificationGateQuery { project_id: id, card_id, gate_id }).await?;
    Ok(Json(VerificationRunDto::from(&out.run)))
}

#[derive(Deserialize)]
struct ListRunsQuery {
    stage: Option<String>,
}

async fn list_runs(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Query(query): Query<ListRunsQuery>,
) -> Result<Json<Vec<VerificationRunDto>>, ApiError> {
    let handler = ListCardVerificationRunsHandler::new(state.runtime.verification_runs());
    let out = handler
        .handle(ListCardVerificationRunsQuery { project_id: id, card_id, stage: query.stage })
        .await?;
    Ok(Json(out.runs.iter().map(VerificationRunDto::from).collect()))
}

struct PortValidation(String);

impl From<PortValidation> for ApiError {
    fn from(value: PortValidation) -> Self {
        Self::from(orch_application::shared::ports::PortError::Validation(value.0))
    }
}
