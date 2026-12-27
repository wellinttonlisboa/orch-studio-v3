use application::merge_request::use_cases::{
    AskAgentAboutMergeRequestCommand, AskAgentAboutMergeRequestHandler, CardMergeRequestQuery,
    GetCardMergeRequestHandler, GetProjectHostHandler, ListMergeRequestsHandler,
    ListMergeRequestsQuery, OpenMergeRequestCommand, OpenMergeRequestHandler,
    ReadMergeRequestCodeHandler, ReadMergeRequestHandler, ReadMergeRequestQuery,
    SaveHostKeyCommand, SaveHostKeyHandler,
};
use application::shared::ports::PortError;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use contracts::agent_run::AgentRunSnapshotDto;
use contracts::merge_request::{
    AskAgentAboutMergeRequestBody, MergeRequestCodeDto, MergeRequestDto, MergeRequestPageDto,
    MergeRequestPlanDto, MergeRequestSummaryDto, OpenMergeRequestBody, OpenedMergeRequestDto,
    ProjectHostDto, SaveHostKeyBody,
};
use domain::{MergeRequestSearch, MergeRequestView};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::routes::card_orchestration::stage_execution;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/code-host", get(host))
        .route("/api/projects/{id}/code-host/key", put(save_key))
        .route("/api/projects/{id}/merge-requests", get(list))
        .route("/api/projects/{id}/merge-requests/{number}", get(read))
        .route("/api/projects/{id}/merge-requests/{number}/code", get(code))
        .route("/api/projects/{id}/merge-requests/{number}/agent", post(ask_agent))
        .route("/api/projects/{id}/cards/{card_id}/merge-request", get(of_card).post(open))
        .route("/api/projects/{id}/cards/{card_id}/merge-request/plan", get(plan))
}

async fn host(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ProjectHostDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = GetProjectHostHandler::new(runtime.project_host(), runtime.merge_request_host());
    Ok(Json(handler.handle(&id).await?.into()))
}

async fn save_key(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<SaveHostKeyBody>,
) -> Result<StatusCode, ApiError> {
    let runtime = &state.runtime;
    let command = SaveHostKeyCommand { project_id: id, host: body.address, key: body.key };
    SaveHostKeyHandler::new(runtime.project_host(), runtime.merge_request_host(), runtime.clock())
        .handle(command)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Blank values are the same as missing ones.
#[derive(Debug, Default, Deserialize)]
struct ListParams {
    #[serde(default)]
    view: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    after: String,
}

async fn list(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<ListParams>,
) -> Result<Json<MergeRequestPageDto>, ApiError> {
    let runtime = &state.runtime;
    let view = if params.view.is_empty() {
        MergeRequestView::default()
    } else {
        MergeRequestView::parse(&params.view)
            .ok_or_else(|| PortError::invalid("request.invalid_value", params.view))?
    };
    let after = Some(params.after).filter(|own| !own.is_empty());
    let handler = ListMergeRequestsHandler::new(
        runtime.project_host(),
        runtime.merge_request_host(),
        runtime.boards(),
        runtime.worktree_specs(),
    );
    let search = MergeRequestSearch { view, text: params.text, after };
    Ok(Json(handler.handle(ListMergeRequestsQuery { project_id: id, search }).await?.into()))
}

async fn read(
    State(state): State<AppState>,
    Path((project_id, number)): Path<(String, u64)>,
) -> Result<Json<MergeRequestDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = ReadMergeRequestHandler::new(
        runtime.project_host(),
        runtime.merge_request_host(),
        runtime.boards(),
        runtime.worktree_specs(),
    );
    Ok(Json(handler.handle(ReadMergeRequestQuery { project_id, number }).await?.into()))
}

async fn code(
    State(state): State<AppState>,
    Path((project_id, number)): Path<(String, u64)>,
) -> Result<Json<MergeRequestCodeDto>, ApiError> {
    let runtime = &state.runtime;
    let handler =
        ReadMergeRequestCodeHandler::new(runtime.project_host(), runtime.merge_request_host());
    Ok(Json(handler.handle(ReadMergeRequestQuery { project_id, number }).await?.into()))
}

async fn ask_agent(
    State(state): State<AppState>,
    Path((project_id, number)): Path<(String, u64)>,
    Json(body): Json<AskAgentAboutMergeRequestBody>,
) -> Result<Json<AgentRunSnapshotDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = AskAgentAboutMergeRequestHandler {
        host: runtime.project_host(),
        merge_requests: runtime.merge_request_host(),
        plans: runtime.merge_request_plans(),
        boards: runtime.boards(),
        specs: runtime.worktree_specs(),
        executor: runtime.agent_run_executor(),
        runs: runtime.agent_run_registry(),
        execution: stage_execution(&state),
    };
    let command = AskAgentAboutMergeRequestCommand { project_id, number, request: body.into() };
    Ok(Json(handler.handle(command).await?.into()))
}

async fn of_card(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<Option<MergeRequestSummaryDto>>, ApiError> {
    let runtime = &state.runtime;
    let handler = GetCardMergeRequestHandler::new(
        runtime.project_host(),
        runtime.merge_request_host(),
        runtime.worktree_specs(),
    );
    let own = handler.handle(CardMergeRequestQuery { project_id, card_id }).await?;
    Ok(Json(own.map(Into::into)))
}

async fn plan(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<MergeRequestPlanDto>, ApiError> {
    let plans = state.runtime.merge_request_plans();
    Ok(Json(plans.handle(CardMergeRequestQuery { project_id, card_id }).await?.into()))
}

async fn open(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<OpenMergeRequestBody>,
) -> Result<Json<OpenedMergeRequestDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = OpenMergeRequestHandler::new(
        runtime.project_host(),
        runtime.merge_request_host(),
        runtime.merge_request_plans(),
    );
    let number = handler
        .handle(OpenMergeRequestCommand {
            project_id,
            card_id,
            title: body.title,
            description: body.description,
            target: body.target_branch,
            draft: body.draft,
        })
        .await?;
    Ok(Json(OpenedMergeRequestDto { number: u32::try_from(number).unwrap_or(u32::MAX) }))
}
