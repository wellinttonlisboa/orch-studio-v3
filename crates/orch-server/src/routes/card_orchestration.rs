use std::convert::Infallible;

use axum::extract::{Path, State};
use axum::response::sse::{Event, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
use orch_application::board::use_cases::approve_card_gate::{
    ApproveCardGateHandler, ApproveCardGateQuery,
};
use orch_application::board::use_cases::get_card_live_run::{
    GetCardLiveRunHandler, GetCardLiveRunQuery,
};
use orch_application::board::use_cases::get_card_review_report::{
    GetCardReviewReportHandler, GetCardReviewReportQuery,
};
use orch_application::board::use_cases::get_card_run_snapshot::{
    GetCardRunSnapshotHandler, GetCardRunSnapshotQuery,
};
use orch_application::board::use_cases::read_card_artifact::{
    ReadCardArtifactHandler, ReadCardArtifactQuery,
};
use orch_application::board::use_cases::reconcile_card::{
    ReconcileCardHandler, ReconcileCardQuery,
};
use orch_application::board::use_cases::run_card_review_checks::{
    RunCardReviewChecksHandler, RunCardReviewChecksQuery,
};
use orch_application::board::use_cases::save_card_artifact::{
    SaveCardArtifactHandler, SaveCardArtifactQuery,
};
use orch_application::board::use_cases::start_card_phase_run::{
    StartCardPhaseRunHandler, StartCardPhaseRunQuery,
};
use orch_application::board::use_cases::stop_card_live_run::{
    StopCardLiveRunHandler, StopCardLiveRunQuery,
};
use orch_application::board::use_cases::submit_card_verdict::{
    SubmitCardVerdictHandler, SubmitCardVerdictQuery,
};
use orch_application::board::use_cases::subscribe_card_run_events::{
    SubscribeCardRunEventsHandler, SubscribeCardRunEventsQuery,
};
use orch_application::board::use_cases::trigger_card_auto_fix::{
    TriggerCardAutoFixHandler, TriggerCardAutoFixQuery,
};
use orch_contracts::board::{
    AgentRunEventDto, AgentRunSnapshotDto, ApproveGateBody, CardArtifactDto, CardDto,
    CardReconcileDto, CardReconcileParts, CardReviewReportDto, CardReviewReportParts,
    SubmitCardVerdictBody,
};
use serde::Deserialize;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/board/cards/{card_id}/reconcile", get(reconcile))
        .route(
            "/api/projects/{id}/board/cards/{card_id}/artifacts",
            get(read_artifact).put(save_artifact),
        )
        .route("/api/projects/{id}/board/cards/{card_id}/gates/approve", post(approve_gate))
        .route("/api/projects/{id}/board/cards/{card_id}/runs", post(start_run).get(live_run))
        .route("/api/projects/{id}/board/cards/{card_id}/runs/stop", post(stop_run))
        .route("/api/projects/{id}/board/cards/{card_id}/runs/{run_id}/stream", get(stream_run))
        .route("/api/projects/{id}/board/cards/{card_id}/runs/{run_id}/snapshot", get(run_snapshot))
        .route("/api/projects/{id}/board/cards/{card_id}/review", get(review_report))
        .route("/api/projects/{id}/board/cards/{card_id}/review/checks", post(run_review_checks))
        .route("/api/projects/{id}/board/cards/{card_id}/review/auto-fix", post(trigger_auto_fix))
        .route("/api/projects/{id}/board/cards/{card_id}/review/verdict", post(submit_verdict))
}

async fn reconcile(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<CardReconcileDto>, ApiError> {
    let handler = ReconcileCardHandler::new(
        state.runtime.boards(),
        state.runtime.card_artifacts(),
        state.runtime.card_review_reports(),
        state.runtime.agent_run_registry(),
    );
    let out = handler.handle(ReconcileCardQuery { project_id, card_id }).await?;
    Ok(Json(CardReconcileDto::from(CardReconcileParts {
        phase: out.phase,
        active_phases: out.active_phases,
        skipped_phases: out.skipped_phases,
        has_spec: out.has_spec,
        has_plan: out.has_plan,
        has_tasks: out.has_tasks,
        has_prompts: out.has_prompts,
        pending_gate: out.pending_gate,
        next_activity: out.next_activity,
    })))
}

#[derive(Deserialize)]
struct ArtifactQuery {
    path: String,
}

async fn read_artifact(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    axum::extract::Query(query): axum::extract::Query<ArtifactQuery>,
) -> Result<Json<CardArtifactDto>, ApiError> {
    let handler =
        ReadCardArtifactHandler::new(state.runtime.boards(), state.runtime.card_artifacts());
    let relative_path = query.path;
    let out = handler
        .handle(ReadCardArtifactQuery { project_id, card_id, relative_path: relative_path.clone() })
        .await?;
    Ok(Json(CardArtifactDto { relative_path, content: out.content }))
}

async fn save_artifact(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<CardArtifactDto>,
) -> Result<(), ApiError> {
    let handler =
        SaveCardArtifactHandler::new(state.runtime.boards(), state.runtime.card_artifacts());
    handler
        .handle(SaveCardArtifactQuery {
            project_id,
            card_id,
            relative_path: body.relative_path,
            content: body.content,
        })
        .await?;
    Ok(())
}

async fn approve_gate(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<ApproveGateBody>,
) -> Result<Json<CardDto>, ApiError> {
    let handler = ApproveCardGateHandler::new(state.runtime.boards());
    let out = handler.handle(ApproveCardGateQuery { project_id, card_id, gate: body.gate }).await?;
    Ok(Json(CardDto::from(out.card)))
}

#[derive(Deserialize)]
struct StartRunBody {
    phase: Option<String>,
    provider_slug: String,
    prompt: Option<String>,
}

async fn start_run(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<StartRunBody>,
) -> Result<Json<AgentRunSnapshotDto>, ApiError> {
    let handler = StartCardPhaseRunHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.agent_run_executor(),
        state.runtime.agent_run_registry(),
    );
    let out = handler
        .handle(StartCardPhaseRunQuery {
            project_id,
            card_id,
            phase: body.phase,
            provider_slug: body.provider_slug,
            prompt: body.prompt,
        })
        .await?;
    Ok(Json(AgentRunSnapshotDto::from(out.snapshot)))
}

async fn live_run(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<Option<AgentRunSnapshotDto>>, ApiError> {
    let handler = GetCardLiveRunHandler::new(state.runtime.agent_run_registry());
    let out = handler.handle(GetCardLiveRunQuery { project_id, card_id }).await?;
    Ok(Json(out.snapshot.map(AgentRunSnapshotDto::from)))
}

async fn stop_run(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<AgentRunSnapshotDto>, ApiError> {
    let handler = StopCardLiveRunHandler::new(
        state.runtime.boards(),
        state.runtime.agent_run_executor(),
        state.runtime.agent_run_registry(),
    );
    let out = handler.handle(StopCardLiveRunQuery { project_id, card_id }).await?;
    Ok(Json(AgentRunSnapshotDto::from(out.snapshot)))
}

async fn run_snapshot(
    State(state): State<AppState>,
    Path((project_id, card_id, run_id)): Path<(String, String, String)>,
) -> Result<Json<AgentRunSnapshotDto>, ApiError> {
    let handler = GetCardRunSnapshotHandler::new(state.runtime.agent_run_registry());
    let out = handler.handle(GetCardRunSnapshotQuery { project_id, card_id, run_id }).await?;
    Ok(Json(AgentRunSnapshotDto::from(out.snapshot)))
}

async fn stream_run(
    State(state): State<AppState>,
    Path((project_id, card_id, run_id)): Path<(String, String, String)>,
) -> Result<Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>>, ApiError> {
    let handler = SubscribeCardRunEventsHandler::new(
        state.runtime.agent_run_registry(),
        state.runtime.agent_run_executor(),
    );
    let out = handler.handle(SubscribeCardRunEventsQuery { project_id, card_id, run_id }).await?;
    let rx = out.receiver;
    let stream = BroadcastStream::new(rx).filter_map(|item| {
        item.ok().map(|ev| {
            let dto = AgentRunEventDto::from(ev);
            let data = serde_json::to_string(&dto).unwrap_or_else(|_| "{}".to_owned());
            Ok(Event::default().event("agent_run").data(data))
        })
    });
    Ok(Sse::new(stream))
}

async fn review_report(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<CardReviewReportDto>, ApiError> {
    let handler = GetCardReviewReportHandler::new(
        state.runtime.boards(),
        state.runtime.card_artifacts(),
        state.runtime.card_review_reports(),
    );
    let out = handler.handle(GetCardReviewReportQuery { project_id, card_id }).await?;
    Ok(Json(CardReviewReportDto::from(CardReviewReportParts {
        report: out.report,
        has_review_markdown: out.has_review_markdown,
        gate4_approved: out.gate4_approved,
    })))
}

async fn run_review_checks(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<CardReviewReportDto>, ApiError> {
    let handler = RunCardReviewChecksHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.worktrees(),
        state.runtime.card_review_checks(),
        state.runtime.card_review_git_diff(),
        state.runtime.card_review_reports(),
    );
    let out = handler.handle(RunCardReviewChecksQuery { project_id, card_id }).await?;
    Ok(Json(CardReviewReportDto::from(CardReviewReportParts {
        report: out.report,
        has_review_markdown: out.has_review_markdown,
        gate4_approved: out.gate4_approved,
    })))
}

#[derive(Deserialize)]
struct AutoFixBody {
    provider_slug: String,
}

async fn trigger_auto_fix(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<AutoFixBody>,
) -> Result<Json<AgentRunSnapshotDto>, ApiError> {
    let handler = TriggerCardAutoFixHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.card_review_reports(),
        state.runtime.agent_run_executor(),
        state.runtime.agent_run_registry(),
    );
    let out = handler
        .handle(TriggerCardAutoFixQuery { project_id, card_id, provider_slug: body.provider_slug })
        .await?;
    Ok(Json(AgentRunSnapshotDto::from(out.run)))
}

async fn submit_verdict(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<SubmitCardVerdictBody>,
) -> Result<Json<CardDto>, ApiError> {
    let handler =
        SubmitCardVerdictHandler::new(state.runtime.boards(), state.runtime.card_review_reports());
    let out = handler
        .handle(SubmitCardVerdictQuery {
            project_id,
            card_id,
            verdict: body.verdict,
            notes: body.notes,
        })
        .await?;
    Ok(Json(CardDto::from(out.card)))
}
