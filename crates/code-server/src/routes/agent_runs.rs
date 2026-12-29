//! Work of an agent, whatever it is for: following it, reading it again, and answering it.

use std::convert::Infallible;

use application::agent_run::use_cases::{
    AnswerAgentRunHandler, AnswerAgentRunQuery, ChangePlanReminderHandler, ChangePlanReminderQuery,
    GetAgentRunOutputHandler, GetAgentRunOutputQuery, ListPlanRemindersHandler,
    StopAgentRunHandler, StopAgentRunQuery, SubscribeAgentRunHandler, SubscribeAgentRunQuery,
};
use axum::extract::{Path, State};
use axum::response::sse::{Event, Sse};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use contracts::agent_run::{
    AgentRequestAnswerDto, AgentRunEventDto, AgentRunOutputDto, AgentRunSnapshotDto,
    PlanReminderDto,
};
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/runs/{run_id}/stream", get(stream_run))
        .route("/api/projects/{id}/runs/{run_id}/output", get(run_output))
        .route("/api/projects/{id}/runs/{run_id}/stop", post(stop_run))
        .route("/api/projects/{id}/runs/{run_id}/items/{item_id}/answer", post(answer_run))
        .route("/api/projects/{id}/plan-reminders", get(list_plan_reminders))
        .route(
            "/api/projects/{id}/runs/{run_id}/plan-reminder",
            put(keep_plan_reminder).delete(forget_plan_reminder),
        )
}

async fn stop_run(
    State(state): State<AppState>,
    Path((project_id, run_id)): Path<(String, String)>,
) -> Result<Json<AgentRunSnapshotDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = StopAgentRunHandler::new(
        runtime.projects(),
        runtime.agent_sessions(),
        runtime.agent_run_executor(),
        runtime.agent_run_registry(),
        runtime.clock(),
    );
    let out = handler.handle(StopAgentRunQuery { project_id, run_id }).await?;
    Ok(Json(AgentRunSnapshotDto::from(out.snapshot)))
}

async fn run_output(
    State(state): State<AppState>,
    Path((project_id, run_id)): Path<(String, String)>,
) -> Result<Json<AgentRunOutputDto>, ApiError> {
    let handler = GetAgentRunOutputHandler::new(state.runtime.agent_run_history());
    let out = handler.handle(GetAgentRunOutputQuery { project_id, run_id }).await?;
    Ok(Json(AgentRunOutputDto::from(out.record)))
}

async fn list_plan_reminders(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
) -> Result<Json<Vec<PlanReminderDto>>, ApiError> {
    let handler = ListPlanRemindersHandler::new(state.runtime.plan_reminders());
    Ok(Json(handler.handle(project_id).await?.into_iter().map(Into::into).collect()))
}

async fn keep_plan_reminder(
    State(state): State<AppState>,
    Path((project_id, run_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    change_plan_reminder(&state, ChangePlanReminderQuery { project_id, run_id, wanted: true }).await
}

async fn forget_plan_reminder(
    State(state): State<AppState>,
    Path((project_id, run_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    change_plan_reminder(&state, ChangePlanReminderQuery { project_id, run_id, wanted: false })
        .await
}

async fn change_plan_reminder(
    state: &AppState,
    query: ChangePlanReminderQuery,
) -> Result<(), ApiError> {
    let runtime = &state.runtime;
    let handler =
        ChangePlanReminderHandler::new(runtime.agent_run_history(), runtime.plan_reminders());
    Ok(handler.handle(query).await?)
}

async fn answer_run(
    State(state): State<AppState>,
    Path((project_id, run_id, item_id)): Path<(String, String, String)>,
    Json(answer): Json<AgentRequestAnswerDto>,
) -> Result<(), ApiError> {
    let handler = AnswerAgentRunHandler::new(
        state.runtime.agent_run_executor(),
        state.runtime.agent_run_registry(),
    );
    let answer = answer.into();
    handler.handle(AnswerAgentRunQuery { project_id, run_id, item_id, answer }).await?;
    Ok(())
}

async fn stream_run(
    State(state): State<AppState>,
    Path((project_id, run_id)): Path<(String, String)>,
) -> Result<Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>>, ApiError> {
    let handler = SubscribeAgentRunHandler::new(
        state.runtime.agent_run_registry(),
        state.runtime.agent_run_executor(),
    );
    let out = handler.handle(SubscribeAgentRunQuery { project_id, run_id }).await?;
    let first = AgentRunEventDto::Output { output: Box::new(out.subscription.record.into()) };
    // Who falls behind loses events: the stream ends, and the browser comes back for everything.
    let next = BroadcastStream::new(out.subscription.events)
        .map_while(Result::ok)
        .map(AgentRunEventDto::from);
    let stream = tokio_stream::once(first).chain(next).map(|event| {
        let data = serde_json::to_string(&event).unwrap_or_else(|_| "{}".to_owned());
        Ok(Event::default().event("agent_run").data(data))
    });
    Ok(Sse::new(stream))
}
