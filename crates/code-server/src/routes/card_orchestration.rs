use std::convert::Infallible;

use application::agent_profile::use_cases::ResolveStageExecutionHandler;
use application::board::use_cases::answer_card_run_request::{
    AnswerCardRunRequestHandler, AnswerCardRunRequestQuery,
};
use application::board::use_cases::approve_card_gate::{
    ApproveCardGateHandler, ApproveCardGateQuery,
};
use application::board::use_cases::complete_card_release::{
    CompleteCardReleaseHandler, CompleteCardReleaseQuery,
};
use application::board::use_cases::get_card_live_run::{
    GetCardLiveRunHandler, GetCardLiveRunQuery,
};
use application::board::use_cases::get_card_review_report::{
    GetCardReviewReportHandler, GetCardReviewReportQuery,
};
use application::board::use_cases::get_card_rollout::{GetCardRolloutHandler, GetCardRolloutQuery};
use application::board::use_cases::get_card_run_output::{
    GetCardRunOutputHandler, GetCardRunOutputQuery,
};
use application::board::use_cases::get_card_run_snapshot::{
    GetCardRunSnapshotHandler, GetCardRunSnapshotQuery,
};
use application::board::use_cases::list_card_runs::{ListCardRunsHandler, ListCardRunsQuery};
use application::board::use_cases::promote_card_to_production::{
    PromoteCardToProductionHandler, PromoteCardToProductionQuery,
};
use application::board::use_cases::read_card_artifact::{
    ReadCardArtifactHandler, ReadCardArtifactQuery,
};
use application::board::use_cases::reconcile_card::{ReconcileCardHandler, ReconcileCardQuery};
use application::board::use_cases::record_card_deployment::{
    RecordCardDeploymentHandler, RecordCardDeploymentQuery,
};
use application::board::use_cases::run_card_review_checks::{
    RunCardReviewChecksHandler, RunCardReviewChecksQuery,
};
use application::board::use_cases::save_card_artifact::{
    SaveCardArtifactHandler, SaveCardArtifactQuery,
};
use application::board::use_cases::start_card_run::{StartCardRunHandler, StartCardRunQuery};
use application::board::use_cases::stop_card_live_run::{
    StopCardLiveRunHandler, StopCardLiveRunQuery,
};
use application::board::use_cases::submit_card_verdict::{
    SubmitCardVerdictHandler, SubmitCardVerdictQuery,
};
use application::board::use_cases::subscribe_card_run_events::{
    SubscribeCardRunEventsHandler, SubscribeCardRunEventsQuery,
};
use application::board::use_cases::trigger_card_auto_fix::{
    TriggerCardAutoFixHandler, TriggerCardAutoFixQuery,
};
use application::board::use_cases::update_card_rollout_validation::{
    UpdateCardRolloutValidationHandler, UpdateCardRolloutValidationQuery,
};
use axum::extract::{Path, State};
use axum::response::sse::{Event, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
use contracts::board::{
    AgentRequestAnswerDto, AgentRunEventDto, AgentRunOutputDto, AgentRunSnapshotDto,
    AgentRunSummaryDto, ApproveGateBody, CardArtifactDto, CardDto, CardReconcileDto,
    CardReconcileParts, CardReviewReportDto, CardReviewReportParts, CardRolloutDto,
    CardRolloutParts, CardRolloutRecordDto, CompleteCardReleaseBody, CompleteCardReleaseDto,
    PromoteCardToProductionDto, RecordCardDeploymentBody, SubmitCardVerdictBody,
    UpdateCardRolloutValidationBody,
};
use serde::Deserialize;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/cards/{card_id}/reconcile", get(reconcile))
        .route(
            "/api/projects/{id}/cards/{card_id}/artifacts",
            get(read_artifact).put(save_artifact),
        )
        .route("/api/projects/{id}/cards/{card_id}/gates/approve", post(approve_gate))
        .route("/api/projects/{id}/cards/{card_id}/runs", post(start_run).get(live_run))
        .route("/api/projects/{id}/cards/{card_id}/runs/stop", post(stop_run))
        .route("/api/projects/{id}/cards/{card_id}/runs/{run_id}/stream", get(stream_run))
        .route("/api/projects/{id}/cards/{card_id}/runs/{run_id}/snapshot", get(run_snapshot))
        .route("/api/projects/{id}/cards/{card_id}/runs/{run_id}/output", get(run_output))
        .route(
            "/api/projects/{id}/cards/{card_id}/runs/{run_id}/items/{item_id}/answer",
            post(answer_run_request),
        )
        .route("/api/projects/{id}/cards/{card_id}/runs/history", get(list_runs))
        .route("/api/projects/{id}/cards/{card_id}/review", get(review_report))
        .route("/api/projects/{id}/cards/{card_id}/review/checks", post(run_review_checks))
        .route("/api/projects/{id}/cards/{card_id}/review/auto-fix", post(trigger_auto_fix))
        .route("/api/projects/{id}/cards/{card_id}/review/verdict", post(submit_verdict))
        .route("/api/projects/{id}/cards/{card_id}/rollout", get(get_rollout))
        .route("/api/projects/{id}/cards/{card_id}/rollout/deployment", post(record_deployment))
        .route(
            "/api/projects/{id}/cards/{card_id}/rollout/validation",
            post(update_rollout_validation),
        )
        .route("/api/projects/{id}/cards/{card_id}/rollout/promote", post(promote_rollout))
        .route("/api/projects/{id}/cards/{card_id}/rollout/complete", post(complete_rollout))
}

fn stage_execution(state: &AppState) -> ResolveStageExecutionHandler<'_> {
    ResolveStageExecutionHandler::new(
        state.runtime.stage_agent_reader(),
        state.runtime.provider_model_catalog(),
        state.runtime.connect_mcp_servers(),
    )
}

async fn reconcile(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<CardReconcileDto>, ApiError> {
    let handler =
        ReconcileCardHandler::new(state.runtime.boards(), state.runtime.card_situations());
    let out = handler.handle(ReconcileCardQuery { project_id, card_id }).await?;
    Ok(Json(CardReconcileDto::from(CardReconcileParts {
        stage: out.stage,
        active_stages: out.active_stages,
        skipped_stages: out.skipped_stages,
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
    stage: Option<String>,
    profile_slug: Option<String>,
    provider_slug: Option<String>,
    prompt: Option<String>,
}

async fn start_run(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<StartRunBody>,
) -> Result<Json<AgentRunSnapshotDto>, ApiError> {
    let handler = StartCardRunHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.card_artifacts(),
        state.runtime.agent_questions(),
        state.runtime.agent_run_executor(),
        state.runtime.agent_run_registry(),
        stage_execution(&state),
    );
    let out = handler
        .handle(StartCardRunQuery {
            project_id,
            card_id,
            stage: body.stage,
            profile_slug: body.profile_slug,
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
        state.runtime.agent_run_executor(),
        state.runtime.agent_run_registry(),
    );
    let out = handler.handle(StopCardLiveRunQuery { project_id, card_id }).await?;
    Ok(Json(AgentRunSnapshotDto::from(out.snapshot)))
}

async fn answer_run_request(
    State(state): State<AppState>,
    Path((project_id, card_id, run_id, item_id)): Path<(String, String, String, String)>,
    Json(answer): Json<AgentRequestAnswerDto>,
) -> Result<(), ApiError> {
    let handler = AnswerCardRunRequestHandler::new(
        state.runtime.agent_run_executor(),
        state.runtime.agent_run_registry(),
    );
    let answer = answer.into();
    handler
        .handle(AnswerCardRunRequestQuery { project_id, card_id, run_id, item_id, answer })
        .await
        .map_err(ApiError::from)
}

async fn run_snapshot(
    State(state): State<AppState>,
    Path((project_id, card_id, run_id)): Path<(String, String, String)>,
) -> Result<Json<AgentRunSnapshotDto>, ApiError> {
    let handler = GetCardRunSnapshotHandler::new(state.runtime.agent_run_registry());
    let out = handler.handle(GetCardRunSnapshotQuery { project_id, card_id, run_id }).await?;
    Ok(Json(AgentRunSnapshotDto::from(out.snapshot)))
}

async fn run_output(
    State(state): State<AppState>,
    Path((project_id, card_id, run_id)): Path<(String, String, String)>,
) -> Result<Json<AgentRunOutputDto>, ApiError> {
    let handler = GetCardRunOutputHandler::new(state.runtime.agent_run_history());
    let out = handler.handle(GetCardRunOutputQuery { project_id, card_id, run_id }).await?;
    Ok(Json(AgentRunOutputDto::from(out.record)))
}

async fn list_runs(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<Vec<AgentRunSummaryDto>>, ApiError> {
    let handler = ListCardRunsHandler::new(state.runtime.agent_run_history());
    let out = handler.handle(ListCardRunsQuery { project_id, card_id }).await?;
    Ok(Json(out.runs.into_iter().map(Into::into).collect()))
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

async fn trigger_auto_fix(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<AgentRunSnapshotDto>, ApiError> {
    let handler = TriggerCardAutoFixHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.card_review_reports(),
        state.runtime.agent_run_executor(),
        state.runtime.agent_run_registry(),
        stage_execution(&state),
    );
    let out = handler.handle(TriggerCardAutoFixQuery { project_id, card_id }).await?;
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
    let handler = CompleteCardReleaseHandler::new(
        state.runtime.boards(),
        state.runtime.card_rollouts(),
        state.runtime.evaluate_card_gates_handler(),
    );
    let out = handler
        .handle(CompleteCardReleaseQuery {
            project_id,
            card_id,
            postmortem_summary: body.postmortem_summary,
        })
        .await?;
    Ok(Json(CompleteCardReleaseDto::from_parts(out.card, out.record)))
}
