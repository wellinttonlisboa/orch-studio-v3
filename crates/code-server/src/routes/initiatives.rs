//! Initiatives: create, show, approve the contract, stop, cancel, review.

use application::initiative::use_cases::{
    ApproveInitiativeContractHandler, CancelInitiativeHandler, CancelInitiativeQuery,
    CreateInitiativeHandler, CreateInitiativeQuery, ReadInitiativeHandler, ReadInitiativesHandler,
    RequestInitiativeChangesHandler, RequestInitiativeChangesQuery,
    ReviewInitiativeChangesetHandler, StopInitiativeHandler,
};
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use contracts::initiative::InitiativeDto;
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/initiatives", get(list_initiatives).post(create_initiative))
        .route("/api/initiatives/{id}", get(show_initiative))
        .route("/api/initiatives/{id}/approve-contract", post(approve_contract))
        .route("/api/initiatives/{id}/request-changes", post(request_changes))
        .route("/api/initiatives/{id}/stop", post(stop_initiative))
        .route("/api/initiatives/{id}/cancel", post(cancel_initiative))
        .route("/api/initiatives/{id}/review-changeset", post(review_changeset))
}

#[derive(Deserialize)]
struct CreateBody {
    title: Option<String>,
    workspace_id: String,
    project_ids: Vec<String>,
    prompt: String,
    provider_slug: Option<String>,
}

#[derive(Deserialize)]
struct FeedbackBody {
    feedback: String,
}

#[derive(Deserialize)]
struct CancelBody {
    confirmed: bool,
}

async fn list_initiatives(
    State(state): State<AppState>,
) -> Result<Json<Vec<InitiativeDto>>, ApiError> {
    let handler = ReadInitiativesHandler::new(state.runtime.initiative_studio());
    let out = handler.handle().await?;
    Ok(Json(out.iter().map(InitiativeDto::from).collect()))
}

async fn create_initiative(
    State(state): State<AppState>,
    Json(body): Json<CreateBody>,
) -> Result<Json<InitiativeDto>, ApiError> {
    let handler = CreateInitiativeHandler::new(state.runtime.initiative_studio());
    let out = handler
        .handle(CreateInitiativeQuery {
            title: body.title.unwrap_or_default(),
            workspace_id: body.workspace_id,
            project_ids: body.project_ids,
            prompt: body.prompt,
            provider_slug: body.provider_slug.unwrap_or_else(|| "claude_code".to_owned()),
        })
        .await?;
    Ok(Json(InitiativeDto::from(&out)))
}

async fn show_initiative(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<InitiativeDto>, ApiError> {
    let handler = ReadInitiativeHandler::new(state.runtime.initiative_studio());
    let out = handler.handle(&id).await?;
    Ok(Json(InitiativeDto::from(&out)))
}

async fn approve_contract(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<InitiativeDto>, ApiError> {
    let handler = ApproveInitiativeContractHandler::new(state.runtime.initiative_studio());
    let out = handler.handle(&id).await?;
    Ok(Json(InitiativeDto::from(&out)))
}

async fn request_changes(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<FeedbackBody>,
) -> Result<Json<InitiativeDto>, ApiError> {
    let handler = RequestInitiativeChangesHandler::new(state.runtime.initiative_studio());
    let out = handler.handle(RequestInitiativeChangesQuery { id, feedback: body.feedback }).await?;
    Ok(Json(InitiativeDto::from(&out)))
}

async fn stop_initiative(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<InitiativeDto>, ApiError> {
    let handler = StopInitiativeHandler::new(state.runtime.initiative_studio());
    let out = handler.handle(&id).await?;
    Ok(Json(InitiativeDto::from(&out)))
}

async fn cancel_initiative(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<CancelBody>,
) -> Result<Json<InitiativeDto>, ApiError> {
    let handler = CancelInitiativeHandler::new(state.runtime.initiative_studio());
    let out = handler.handle(CancelInitiativeQuery { id, confirmed: body.confirmed }).await?;
    Ok(Json(InitiativeDto::from(&out)))
}

async fn review_changeset(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<InitiativeDto>, ApiError> {
    let handler = ReviewInitiativeChangesetHandler::new(state.runtime.initiative_studio());
    let out = handler.handle(&id).await?;
    Ok(Json(InitiativeDto::from(&out)))
}
