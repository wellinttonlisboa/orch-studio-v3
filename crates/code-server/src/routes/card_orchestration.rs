use application::agent_profile::use_cases::ResolveStageExecutionHandler;
use application::agent_run::use_cases::{ListAgentRunsHandler, ListAgentRunsQuery};
use application::board::use_cases::approve_card_gate::{
    ApproveCardGateHandler, ApproveCardGateQuery,
};
use application::board::use_cases::build_card_run_prompt::BuildCardRunPromptHandler;
use application::board::use_cases::complete_card_release::{
    CompleteCardReleaseHandler, CompleteCardReleaseQuery,
};
use application::board::use_cases::dismiss_review_finding::{
    DismissReviewFindingCommand, DismissReviewFindingHandler,
};
use application::board::use_cases::get_card_checks::{GetCardChecksHandler, GetCardChecksQuery};
use application::board::use_cases::get_card_live_run::{
    GetCardLiveRunHandler, GetCardLiveRunQuery,
};
use application::board::use_cases::get_card_review_report::{
    GetCardReviewReportHandler, GetCardReviewReportQuery,
};
use application::board::use_cases::get_card_rollout::{GetCardRolloutHandler, GetCardRolloutQuery};
use application::board::use_cases::list_card_task_prompts::{
    ListCardTaskPromptsHandler, ListCardTaskPromptsQuery,
};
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
use application::board::use_cases::save_task_guidance::{
    SaveTaskGuidanceCommand, SaveTaskGuidanceHandler,
};
use application::board::use_cases::start_card_run::{StartCardRunHandler, StartCardRunQuery};
use application::board::use_cases::stop_card_live_run::{
    StopCardLiveRunHandler, StopCardLiveRunQuery,
};
use application::board::use_cases::submit_card_verdict::{
    SubmitCardVerdictHandler, SubmitCardVerdictQuery,
};
use application::board::use_cases::tick_checklist_item::{
    TickChecklistItemCommand, TickChecklistItemHandler,
};
use application::board::use_cases::trigger_card_auto_fix::{
    TriggerCardAutoFixHandler, TriggerCardAutoFixQuery,
};
use application::board::use_cases::update_card_rollout_validation::{
    UpdateCardRolloutValidationHandler, UpdateCardRolloutValidationQuery,
};
use application::shared::ports::PortError;
use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use contracts::agent_run::{AgentRunSnapshotDto, AgentRunSummaryDto};
use contracts::board::{
    ApproveGateBody, CardArtifactDto, CardChecksDto, CardDto, CardReconcileDto, CardReconcileParts,
    CardReviewReportDto, CardReviewReportParts, CardRolloutDto, CardRolloutParts,
    CardRolloutRecordDto, CompleteCardReleaseBody, CompleteCardReleaseDto,
    DismissReviewFindingBody, FixReviewFindingsBody, PromoteCardToProductionDto,
    RecordCardDeploymentBody, SaveTaskGuidanceBody, SubmitCardVerdictBody, TaskPromptDto,
    TickChecklistItemBody, UpdateCardRolloutValidationBody,
};
use domain::{AgentRunOwner, CardId};
use serde::Deserialize;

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
        .route("/api/projects/{id}/cards/{card_id}/runs/history", get(list_runs))
        .route("/api/projects/{id}/cards/{card_id}/review", get(review_report))
        .route("/api/projects/{id}/cards/{card_id}/review/checks", post(run_review_checks))
        .route("/api/projects/{id}/cards/{card_id}/review/auto-fix", post(trigger_auto_fix))
        .route(
            "/api/projects/{id}/cards/{card_id}/review/findings/{finding_id}/dismissal",
            put(dismiss_finding),
        )
        .route("/api/projects/{id}/cards/{card_id}/checks", get(card_checks))
        .route(
            "/api/projects/{id}/cards/{card_id}/checks/checklist/{item_id}",
            put(tick_checklist_item),
        )
        .route("/api/projects/{id}/cards/{card_id}/tasks", get(task_prompts))
        .route(
            "/api/projects/{id}/cards/{card_id}/tasks/{task_id}/guidance",
            put(save_task_guidance),
        )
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

pub(super) fn stage_execution(state: &AppState) -> ResolveStageExecutionHandler<'_> {
    ResolveStageExecutionHandler::new(
        state.runtime.stage_agent_reader(),
        state.runtime.provider_model_catalog(),
        state.runtime.connect_mcp_servers(),
        state.runtime.skill_reader(),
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
        has_spec: out.has_spec,
        has_plan: out.has_plan,
        has_tasks: out.has_tasks,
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
    let handler =
        ApproveCardGateHandler::new(state.runtime.boards(), state.runtime.card_stage_change());
    let out = handler.handle(ApproveCardGateQuery { project_id, card_id, gate: body.gate }).await?;
    Ok(Json(CardDto::from(out.card)))
}

#[derive(Deserialize)]
struct StartRunBody {
    stage: Option<String>,
    check: Option<String>,
    profile_slug: Option<String>,
    provider_slug: Option<String>,
    prompt: Option<String>,
}

async fn start_run(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<StartRunBody>,
) -> Result<Json<AgentRunSnapshotDto>, ApiError> {
    let prompts = BuildCardRunPromptHandler {
        boards: state.runtime.boards(),
        artifacts: state.runtime.card_artifacts(),
        specs: state.runtime.spec_kit_store(),
        questions: state.runtime.agent_questions(),
        card_issues: state.runtime.card_issues(),
        worktree_specs: state.runtime.worktree_specs(),
    };
    let handler = StartCardRunHandler {
        projects: state.runtime.projects(),
        boards: state.runtime.boards(),
        prompts,
        executor: state.runtime.agent_run_executor(),
        runs: state.runtime.agent_run_registry(),
        execution: stage_execution(&state),
        folders: state.runtime.card_folders(),
        recall: state.runtime.recall(),
        learning: state.runtime.learning(),
    };
    let out = handler
        .handle(StartCardRunQuery {
            project_id,
            card_id,
            stage: body.stage,
            check: body.check,
            profile_slug: body.profile_slug,
            provider_slug: body.provider_slug,
            prompt: body.prompt,
        })
        .await?;
    Ok(Json(AgentRunSnapshotDto::from(out.snapshot)))
}

async fn card_checks(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<CardChecksDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = GetCardChecksHandler::new(
        runtime.boards(),
        runtime.card_artifacts(),
        runtime.spec_checks(),
    );
    Ok(Json(handler.handle(GetCardChecksQuery { project_id, card_id }).await?.into()))
}

async fn tick_checklist_item(
    State(state): State<AppState>,
    Path((project_id, card_id, item_id)): Path<(String, String, String)>,
    Json(TickChecklistItemBody { checked }): Json<TickChecklistItemBody>,
) -> Result<(), ApiError> {
    let runtime = &state.runtime;
    let handler = TickChecklistItemHandler::new(runtime.boards(), runtime.card_artifacts());
    let command = TickChecklistItemCommand { project_id, card_id, item_id, checked };
    Ok(handler.handle(command).await?)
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

async fn list_runs(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<Vec<AgentRunSummaryDto>>, ApiError> {
    let owner = AgentRunOwner::Card(CardId::new(card_id).map_err(PortError::rejected)?);
    let handler = ListAgentRunsHandler::new(state.runtime.agent_run_history());
    let out = handler.handle(ListAgentRunsQuery { project_id, owner }).await?;
    Ok(Json(out.runs.into_iter().map(Into::into).collect()))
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
        verdict_approved: out.verdict_approved,
    })))
}

async fn run_review_checks(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<CardReviewReportDto>, ApiError> {
    let handler = RunCardReviewChecksHandler {
        projects: state.runtime.projects(),
        boards: state.runtime.boards(),
        worktrees: state.runtime.worktrees(),
        specs: state.runtime.worktree_specs(),
        checks: state.runtime.card_review_checks(),
        diffs: state.runtime.card_review_git_diff(),
        reports: state.runtime.card_review_reports(),
        gates: state.runtime.verification_gates(),
        run_gate: state.runtime.run_verification_gate_handler(),
    };
    let out = handler.handle(RunCardReviewChecksQuery { project_id, card_id }).await?;
    Ok(Json(CardReviewReportDto::from(CardReviewReportParts {
        report: out.report,
        has_review_markdown: out.has_review_markdown,
        verdict_approved: out.verdict_approved,
    })))
}

async fn trigger_auto_fix(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<FixReviewFindingsBody>,
) -> Result<Json<AgentRunSnapshotDto>, ApiError> {
    let handler = TriggerCardAutoFixHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.card_review_reports(),
        state.runtime.agent_run_executor(),
        state.runtime.agent_run_registry(),
        stage_execution(&state),
        state.runtime.card_folders(),
    );
    let out = handler
        .handle(TriggerCardAutoFixQuery { project_id, card_id, finding_ids: body.finding_ids })
        .await?;
    Ok(Json(AgentRunSnapshotDto::from(out.run)))
}

async fn dismiss_finding(
    State(state): State<AppState>,
    Path((project_id, card_id, finding_id)): Path<(String, String, String)>,
    Json(body): Json<DismissReviewFindingBody>,
) -> Result<(), ApiError> {
    let handler = DismissReviewFindingHandler::new(
        state.runtime.boards(),
        state.runtime.card_review_reports(),
    );
    let reason = body.reason;
    let command = DismissReviewFindingCommand { project_id, card_id, finding_id, reason };
    Ok(handler.handle(command).await?)
}

async fn task_prompts(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<Vec<TaskPromptDto>>, ApiError> {
    let handler =
        ListCardTaskPromptsHandler::new(state.runtime.boards(), state.runtime.card_artifacts());
    let all = handler.handle(ListCardTaskPromptsQuery { project_id, card_id }).await?;
    Ok(Json(all.into_iter().map(Into::into).collect()))
}

async fn save_task_guidance(
    State(state): State<AppState>,
    Path((project_id, card_id, task_id)): Path<(String, String, String)>,
    Json(body): Json<SaveTaskGuidanceBody>,
) -> Result<(), ApiError> {
    let handler =
        SaveTaskGuidanceHandler::new(state.runtime.boards(), state.runtime.card_artifacts());
    let command = SaveTaskGuidanceCommand { project_id, card_id, task_id, text: body.text };
    Ok(handler.handle(command).await?)
}

async fn submit_verdict(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<SubmitCardVerdictBody>,
) -> Result<Json<CardDto>, ApiError> {
    let handler = SubmitCardVerdictHandler::new(
        state.runtime.boards(),
        state.runtime.card_review_reports(),
        state.runtime.card_stage_change(),
    );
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
        state.runtime.card_stage_change(),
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
