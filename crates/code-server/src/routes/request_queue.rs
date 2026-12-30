//! Requests that wait for a plan, and the dispatch that queues or starts them.

use application::request_queue::use_cases::{
    CancelQueuedRequestHandler, EnqueueRequestHandler, EnqueueRequestOutput, EnqueueRequestQuery,
    FailQueuedRequestHandler, FinishQueuedRequestHandler, ListQueuedRequestsHandler,
    PreflightRequestHandler, PreflightRequestQuery, QueuedChoice, TakeQueuedRequestHandler,
    choice_of,
};
use application::shared::ports::PortError;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use contracts::request_queue::{
    DispatchRequestDto, PreflightRequestDto, QueuedAttachmentDto, QueuedRequestDto,
};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::start_queued_work::{StartQueuedWork, start_queued_work};
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/request-queue", get(list_queue))
        .route("/api/projects/{id}/requests", post(dispatch))
        .route("/api/projects/{id}/requests/preflight", get(preflight))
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
    model_id: Option<String>,
    reasoning_effort: Option<String>,
    permission_ceiling: Option<String>,
    #[serde(default)]
    attachments: Vec<QueuedAttachmentDto>,
}

#[derive(Deserialize)]
struct PreflightQuery {
    work_type: String,
}

async fn preflight(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Query(query): Query<PreflightQuery>,
) -> Result<Json<PreflightRequestDto>, ApiError> {
    let handler =
        PreflightRequestHandler::new(state.runtime.projects(), state.runtime.session_copies());
    let out =
        handler.handle(PreflightRequestQuery { project_id, work_type: query.work_type }).await?;
    Ok(Json(PreflightRequestDto { ready: out.ready, code: out.code }))
}

async fn dispatch(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Json(body): Json<DispatchBody>,
) -> Result<Json<DispatchRequestDto>, ApiError> {
    let choice = QueuedChoice::parse(
        body.model_id,
        body.reasoning_effort,
        body.permission_ceiling,
        body.attachments.into_iter().map(Into::into).collect(),
    )?;
    let handler = EnqueueRequestHandler::new(
        state.runtime.projects(),
        state.runtime.request_queue(),
        state.runtime.plan_limits(),
        state.runtime.session_copies(),
        state.runtime.clock(),
    );
    match handler
        .handle(EnqueueRequestQuery {
            project_id,
            work_type: body.work_type,
            provider_slug: body.provider_slug,
            prompt: body.prompt,
            choice,
        })
        .await?
    {
        EnqueueRequestOutput::Queued(queued) => {
            state.runtime.tell_activity(domain::ActivityEventKind::QueueChanged).await;
            let listed =
                ListQueuedRequestsHandler::new(state.runtime.request_queue()).handle().await?;
            let position =
                listed.iter().find(|own| own.request.id == queued.id).map_or(1, |own| own.position);
            Ok(Json(DispatchRequestDto {
                status: "queued".to_owned(),
                queued: Some(QueuedRequestDto::from_request(queued, position)),
                card_id: None,
                session_id: None,
                run_id: None,
            }))
        }
        EnqueueRequestOutput::Start { project_id, work_type, provider_slug, prompt, choice } => {
            let started = start_queued_work(
                &state.runtime,
                StartQueuedWork { project_id, work_type, provider_slug, prompt, choice },
            )
            .await?;
            Ok(Json(DispatchRequestDto {
                status: "started".to_owned(),
                queued: None,
                card_id: started.card,
                session_id: started.session,
                run_id: started.run,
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
        StartQueuedWork {
            project_id: request.project_id.as_str().to_owned(),
            work_type: request.work_type,
            provider_slug: request.provider_slug.clone(),
            prompt: request.prompt.clone(),
            choice: choice_of(&request),
        },
    )
    .await;
    match started {
        Ok(started) => {
            FinishQueuedRequestHandler::new(state.runtime.request_queue())
                .handle(request.id.as_str().to_owned())
                .await?;
            state.runtime.tell_activity(domain::ActivityEventKind::QueueChanged).await;
            Ok(Json(DispatchRequestDto {
                status: "started".to_owned(),
                queued: None,
                card_id: started.card,
                session_id: started.session,
                run_id: started.run,
            }))
        }
        Err(error) => {
            keep_failed(&state, request.id.as_str(), &error).await?;
            Err(error.into())
        }
    }
}

async fn cancel(State(state): State<AppState>, Path(id): Path<String>) -> Result<(), ApiError> {
    CancelQueuedRequestHandler::new(state.runtime.request_queue()).handle(id).await?;
    state.runtime.tell_activity(domain::ActivityEventKind::QueueChanged).await;
    Ok(())
}

async fn keep_failed(state: &AppState, id: &str, error: &PortError) -> Result<(), PortError> {
    let (code, subject) = error.message();
    FailQueuedRequestHandler::new(state.runtime.request_queue())
        .handle(id.to_owned(), code.to_owned(), subject.to_owned())
        .await
}
