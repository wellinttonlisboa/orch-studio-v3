//! Requests that wait for a plan, and the dispatch that queues or starts them.

use application::request_queue::use_cases::{
    CancelQueuedRequestHandler, EnqueueRequestHandler, EnqueueRequestOutput, EnqueueRequestQuery,
    ListQueuedRequestsHandler, TakeQueuedRequestHandler,
};
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use contracts::request_queue::{DispatchRequestDto, QueuedRequestDto};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::start_queued_work::start_queued_work;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/request-queue", get(list_queue))
        .route("/api/projects/{id}/requests", post(dispatch))
        .route("/api/request-queue/{id}/run-now", post(run_now))
        .route("/api/request-queue/{id}/cancel", post(cancel))
}

async fn list_queue(
    State(state): State<AppState>,
) -> Result<Json<Vec<QueuedRequestDto>>, ApiError> {
    let handler = ListQueuedRequestsHandler::new(state.runtime.request_queue());
    Ok(Json(handler.handle().await?.into_iter().map(Into::into).collect()))
}

#[derive(Deserialize)]
struct DispatchBody {
    work_type: String,
    provider_slug: String,
    prompt: String,
}

async fn dispatch(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Json(body): Json<DispatchBody>,
) -> Result<Json<DispatchRequestDto>, ApiError> {
    let handler = EnqueueRequestHandler::new(
        state.runtime.projects(),
        state.runtime.request_queue(),
        state.runtime.plan_limits(),
        state.runtime.clock(),
    );
    match handler
        .handle(EnqueueRequestQuery {
            project_id,
            work_type: body.work_type,
            provider_slug: body.provider_slug,
            prompt: body.prompt,
        })
        .await?
    {
        EnqueueRequestOutput::Queued(queued) => {
            let listed =
                ListQueuedRequestsHandler::new(state.runtime.request_queue()).handle().await?;
            let position =
                listed.iter().find(|own| own.request.id == queued.id).map_or(1, |own| own.position);
            Ok(Json(DispatchRequestDto {
                status: "queued".to_owned(),
                queued: Some(QueuedRequestDto::from_request(queued, position)),
                card_id: None,
                session_id: None,
            }))
        }
        EnqueueRequestOutput::Start { project_id, work_type, provider_slug, prompt } => {
            let started =
                start_queued_work(&state.runtime, project_id, work_type, provider_slug, prompt)
                    .await?;
            Ok(Json(DispatchRequestDto {
                status: "started".to_owned(),
                queued: None,
                card_id: started.card_id,
                session_id: started.session_id,
            }))
        }
    }
}

async fn run_now(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<DispatchRequestDto>, ApiError> {
    let request = TakeQueuedRequestHandler::new(state.runtime.request_queue()).handle(id).await?;
    let started = start_queued_work(
        &state.runtime,
        request.project_id.as_str().to_owned(),
        request.work_type,
        request.provider_slug,
        request.prompt,
    )
    .await?;
    Ok(Json(DispatchRequestDto {
        status: "started".to_owned(),
        queued: None,
        card_id: started.card_id,
        session_id: started.session_id,
    }))
}

async fn cancel(State(state): State<AppState>, Path(id): Path<String>) -> Result<(), ApiError> {
    CancelQueuedRequestHandler::new(state.runtime.request_queue()).handle(id).await?;
    Ok(())
}
