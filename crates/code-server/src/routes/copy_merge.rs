//! Joins the separate copy of a conversation with a project that changed meanwhile.

use application::agent_session::use_cases::{
    AskCopyMergeHandler, AskCopyMergeQuery, DecideCopyMergeHandler, GetCopyMergeHandler,
    MergeDecision,
};
use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use contracts::agent_session::{AskMergeBody, ChooseMergeBody, CopyMergeDto, MergeWorkDto};

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/agent-sessions/{session_id}/copy/merge", get(read).delete(start_over))
        .route("/api/agent-sessions/{session_id}/copy/merge/choices", put(choose))
        .route("/api/agent-sessions/{session_id}/copy/merge/ask", post(ask))
}

async fn read(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<CopyMergeDto>, ApiError> {
    let handler = GetCopyMergeHandler {
        projects: state.runtime.projects(),
        sessions: state.runtime.agent_sessions(),
        copies: state.runtime.session_copies(),
        works: state.runtime.merge_works(),
    };
    Ok(Json(handler.handle(session_id).await?.into()))
}

async fn decide(
    state: &AppState,
    session_id: String,
    decision: MergeDecision,
) -> Result<Json<MergeWorkDto>, ApiError> {
    let handler = DecideCopyMergeHandler {
        projects: state.runtime.projects(),
        sessions: state.runtime.agent_sessions(),
        works: state.runtime.merge_works(),
    };
    Ok(Json(handler.handle(session_id, decision).await?.into()))
}

async fn choose(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    Json(body): Json<ChooseMergeBody>,
) -> Result<Json<MergeWorkDto>, ApiError> {
    let choices = body.choices.into_iter().map(|own| (own.id, own.answer.map(Into::into)));
    decide(&state, session_id, MergeDecision::Choose(choices.collect())).await
}

async fn start_over(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<MergeWorkDto>, ApiError> {
    decide(&state, session_id, MergeDecision::StartOver).await
}

async fn ask(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    Json(body): Json<AskMergeBody>,
) -> Result<(), ApiError> {
    let handler = AskCopyMergeHandler {
        turns: state.runtime.conversation_turns(),
        copies: state.runtime.session_copies(),
        works: state.runtime.merge_works(),
    };
    handler.handle(AskCopyMergeQuery { session_id, conflicts: body.conflicts }).await?;
    Ok(())
}
