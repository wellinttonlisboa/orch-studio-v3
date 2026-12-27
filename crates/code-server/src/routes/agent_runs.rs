//! Work of an agent, whatever it is for: following it, reading it again, and answering it.

use std::convert::Infallible;

use application::agent_run::use_cases::{
    AnswerAgentRunHandler, AnswerAgentRunQuery, GetAgentRunOutputHandler, GetAgentRunOutputQuery,
    SubscribeAgentRunHandler, SubscribeAgentRunQuery,
};
use axum::extract::{Path, State};
use axum::response::sse::{Event, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
use contracts::agent_run::{AgentRequestAnswerDto, AgentRunEventDto, AgentRunOutputDto};
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/runs/{run_id}/stream", get(stream_run))
        .route("/api/projects/{id}/runs/{run_id}/output", get(run_output))
        .route("/api/projects/{id}/runs/{run_id}/items/{item_id}/answer", post(answer_run))
}

async fn run_output(
    State(state): State<AppState>,
    Path((project_id, run_id)): Path<(String, String)>,
) -> Result<Json<AgentRunOutputDto>, ApiError> {
    let handler = GetAgentRunOutputHandler::new(state.runtime.agent_run_history());
    let out = handler.handle(GetAgentRunOutputQuery { project_id, run_id }).await?;
    Ok(Json(AgentRunOutputDto::from(out.record)))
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
