use std::convert::Infallible;

use axum::extract::{Path, State};
use axum::response::sse::{Event, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
use orch_application::agent_profile::use_cases::ResolveStageExecutionHandler;
use orch_application::board::use_cases::approve_card_gate::{
    ApproveCardGateHandler, ApproveCardGateQuery,
};
use orch_application::board::use_cases::complete_card_release::{
    CompleteCardReleaseHandler, CompleteCardReleaseQuery,
};
use orch_application::board::use_cases::get_card_live_run::{
    GetCardLiveRunHandler, GetCardLiveRunQuery,
};
use orch_application::board::use_cases::get_card_review_report::{
    GetCardReviewReportHandler, GetCardReviewReportQuery,
};
use orch_application::board::use_cases::get_card_rollout::{
    GetCardRolloutHandler, GetCardRolloutQuery,
};
use orch_application::board::use_cases::get_card_run_snapshot::{
    GetCardRunSnapshotHandler, GetCardRunSnapshotQuery,
};
use orch_application::board::use_cases::promote_card_to_production::{
    PromoteCardToProductionHandler, PromoteCardToProductionQuery,
};
use orch_application::board::use_cases::read_card_artifact::{
    ReadCardArtifactHandler, ReadCardArtifactQuery,
};
use orch_application::board::use_cases::reconcile_card::{
    ReconcileCardHandler, ReconcileCardQuery,
};
use orch_application::board::use_cases::record_card_deployment::{
    RecordCardDeploymentHandler, RecordCardDeploymentQuery,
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
use orch_application::board::use_cases::unstick_card_agent_run::{
    UnstickCardAgentRunHandler, UnstickCardAgentRunQuery,
};
use orch_application::board::use_cases::update_card_rollout_validation::{
    UpdateCardRolloutValidationHandler, UpdateCardRolloutValidationQuery,
};
use orch_contracts::board::{
    AgentRunEventDto, AgentRunSnapshotDto, ApproveGateBody, CardArtifactDto, CardDto,
    CardReconcileDto, CardReconcileParts, CardReviewReportDto, CardReviewReportParts,
    CardRolloutDto, CardRolloutParts, CardRolloutRecordDto, CompleteCardReleaseBody,
    CompleteCardReleaseDto, PromoteCardToProductionDto, RecordCardDeploymentBody,
    SubmitCardVerdictBody, UpdateCardRolloutValidationBody,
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
        .route("/api/projects/{id}/board/cards/{card_id}/runs/unstick", post(unstick_run))
        .route("/api/projects/{id}/board/cards/{card_id}/runs/{run_id}/stream", get(stream_run))
        .route("/api/projects/{id}/board/cards/{card_id}/runs/{run_id}/snapshot", get(run_snapshot))
        .route("/api/projects/{id}/board/cards/{card_id}/review", get(review_report))
        .route("/api/projects/{id}/board/cards/{card_id}/review/checks", post(run_review_checks))
        .route("/api/projects/{id}/board/cards/{card_id}/review/auto-fix", post(trigger_auto_fix))
        .route("/api/projects/{id}/board/cards/{card_id}/review/verdict", post(submit_verdict))
        .route("/api/projects/{id}/board/cards/{card_id}/rollout", get(get_rollout))
        .route(
            "/api/projects/{id}/board/cards/{card_id}/rollout/deployment",
            post(record_deployment),
        )
        .route(
            "/api/projects/{id}/board/cards/{card_id}/rollout/validation",
            post(update_rollout_validation),
        )
        .route("/api/projects/{id}/board/cards/{card_id}/rollout/promote", post(promote_rollout))
        .route("/api/projects/{id}/board/cards/{card_id}/rollout/complete", post(complete_rollout))
}

fn stage_execution(state: &AppState) -> ResolveStageExecutionHandler<'_> {
    ResolveStageExecutionHandler::new(
        state.runtime.projects(),
        state.runtime.agent_profiles(),
        state.runtime.project_agent_overrides(),
        state.runtime.provider_model_catalog(),
        state.runtime.connect_mcp_servers(),
    )
}

async fn reconcile(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<CardReconcileDto>, ApiError> {
    let handler = ReconcileCardHandler::new(
        state.runtime.boards(),
        state.runtime.card_artifacts(),
        state.runtime.card_review_reports(),
        state.runtime.card_rollouts(),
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
        state.runtime.card_artifacts(),
        state.runtime.agent_questions(),
        state.runtime.agent_run_executor(),
        state.runtime.agent_run_registry(),
        stage_execution(&state),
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

async fn unstick_run(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<CardDto>, ApiError> {
    let handler =
        UnstickCardAgentRunHandler::new(state.runtime.boards(), state.runtime.agent_run_registry());
    let out = handler.handle(UnstickCardAgentRunQuery { project_id, card_id }).await?;
    Ok(Json(CardDto::from(out.card)))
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
        stage_execution(&state),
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

async fn get_rollout(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<CardRolloutDto>, ApiError> {
    let handler = GetCardRolloutHandler::new(
        state.runtime.boards(),
        state.runtime.card_artifacts(),
        state.runtime.card_rollouts(),
    );
    let out = handler.handle(GetCardRolloutQuery { project_id, card_id }).await?;
    Ok(Json(CardRolloutDto::from(CardRolloutParts {
        record: out.record,
        has_release_markdown: out.has_release_markdown,
        has_postmortem_markdown: out.has_postmortem_markdown,
        requires_postmortem: out.requires_postmortem,
    })))
}

async fn record_deployment(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<RecordCardDeploymentBody>,
) -> Result<Json<CardRolloutRecordDto>, ApiError> {
    let handler = RecordCardDeploymentHandler::new(
        state.runtime.boards(),
        state.runtime.card_rollouts(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(RecordCardDeploymentQuery {
            project_id,
            card_id,
            environment: body.environment,
            version: body.version,
            feature_flag: body.feature_flag,
            rollout_percentage: body.rollout_percentage,
            pipeline_url: body.pipeline_url,
            status: body.status,
            notes: body.notes,
        })
        .await?;
    Ok(Json(CardRolloutRecordDto::from_record(out.record)))
}

async fn update_rollout_validation(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<UpdateCardRolloutValidationBody>,
) -> Result<Json<CardRolloutRecordDto>, ApiError> {
    let handler = UpdateCardRolloutValidationHandler::new(
        state.runtime.boards(),
        state.runtime.card_rollouts(),
    );
    let out = handler
        .handle(UpdateCardRolloutValidationQuery {
            project_id,
            card_id,
            validation_id: body.validation_id,
            kind: body.kind,
            code: body.code,
            label: body.label,
            status: body.status,
            evidence_note: body.evidence_note,
        })
        .await?;
    Ok(Json(CardRolloutRecordDto::from_record(out.record)))
}

async fn promote_rollout(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<PromoteCardToProductionDto>, ApiError> {
    let handler =
        PromoteCardToProductionHandler::new(state.runtime.boards(), state.runtime.card_rollouts());
    let out = handler.handle(PromoteCardToProductionQuery { project_id, card_id }).await?;
    Ok(Json(PromoteCardToProductionDto::from_parts(out.card, out.record)))
}

async fn complete_rollout(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<CompleteCardReleaseBody>,
) -> Result<Json<CompleteCardReleaseDto>, ApiError> {
    let handler =
        CompleteCardReleaseHandler::new(state.runtime.boards(), state.runtime.card_rollouts());
    let out = handler
        .handle(CompleteCardReleaseQuery {
            project_id,
            card_id,
            postmortem_summary: body.postmortem_summary,
        })
        .await?;
    Ok(Json(CompleteCardReleaseDto::from_parts(out.card, out.record)))
}
