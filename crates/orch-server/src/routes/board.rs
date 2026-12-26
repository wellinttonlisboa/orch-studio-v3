use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use orch_application::automations::use_cases::{
    DispatchAutomationEventHandler, DispatchAutomationEventQuery,
};
use orch_application::board::use_cases::create_card::{CreateCardHandler, CreateCardQuery};
use orch_application::board::use_cases::delete_card::{DeleteCardHandler, DeleteCardQuery};
use orch_application::board::use_cases::get_board::{GetBoardHandler, GetBoardQuery};
use orch_application::board::use_cases::get_board_projection::{
    GetBoardProjectionHandler, GetBoardProjectionQuery,
};
use orch_application::board::use_cases::get_card_journey::{
    GetCardJourneyHandler, GetCardJourneyQuery,
};
use orch_application::board::use_cases::move_card::MoveCardQuery;
use orch_application::board::use_cases::transition_card_journey_step::{
    TransitionCardJourneyStepHandler, TransitionCardJourneyStepQuery,
};
use orch_application::board::use_cases::update_card::{UpdateCardHandler, UpdateCardQuery};
use orch_application::stage_hook::use_cases::{ExecuteStageHooksHandler, ExecuteStageHooksQuery};
use orch_application::worktree::use_cases::ensure_card_worktree_spec::{
    EnsureCardWorktreeSpecHandler, EnsureCardWorktreeSpecQuery,
};
use orch_application::worktree::use_cases::materialize_card_worktree::{
    MaterializeCardWorktreeHandler, MaterializeCardWorktreeQuery,
};
use orch_contracts::board::{
    BoardDto, BoardProjectionDto, CardDto, CardJourneyDto, TransitionCardJourneyStepBody,
};
use orch_domain::HookTiming;
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/board", get(board))
        .route("/api/projects/{id}/board/cards", post(create_card))
        .route("/api/projects/{id}/board/cards/{card_id}", put(update_card).delete(delete_card))
        .route("/api/projects/{id}/board/cards/{card_id}/move", post(move_card))
        .route("/api/v3/projects/{id}/board/projection", get(board_projection))
        .route("/api/v3/projects/{id}/board/cards/{card_id}/journey", get(card_journey))
        .route(
            "/api/v3/projects/{id}/board/cards/{card_id}/journey/transition",
            post(transition_card_journey),
        )
}

#[derive(Deserialize)]
struct BoardProjectionQueryParams {
    group_by: Option<String>,
    ownership: Option<String>,
    search: Option<String>,
    label_id: Option<String>,
    viewer_handle: Option<String>,
}

async fn board_projection(
    State(state): State<AppState>,
    Path(id): Path<String>,
    axum::extract::Query(params): axum::extract::Query<BoardProjectionQueryParams>,
) -> Result<Json<BoardProjectionDto>, ApiError> {
    let handler = GetBoardProjectionHandler::new(
        state.runtime.boards(),
        state.runtime.card_artifacts(),
        state.runtime.card_review_reports(),
        state.runtime.card_rollouts(),
        state.runtime.agent_run_registry(),
        state.runtime.approvals(),
        state.runtime.label_groups(),
    );
    let out = handler
        .handle(GetBoardProjectionQuery {
            project_id: id,
            group_by: params.group_by,
            ownership: params.ownership,
            search: params.search,
            label_id: params.label_id,
            viewer_handle: params.viewer_handle,
        })
        .await?;
    Ok(Json(BoardProjectionDto::from(out)))
}

async fn card_journey(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<Json<CardJourneyDto>, ApiError> {
    let handler = GetCardJourneyHandler::new(
        state.runtime.boards(),
        state.runtime.card_artifacts(),
        state.runtime.card_review_reports(),
        state.runtime.card_rollouts(),
        state.runtime.agent_run_registry(),
    );
    let out = handler.handle(GetCardJourneyQuery { project_id: id, card_id }).await?;
    Ok(Json(CardJourneyDto::from(out)))
}

async fn transition_card_journey(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<TransitionCardJourneyStepBody>,
) -> Result<Json<CardDto>, ApiError> {
    let journey_handler = GetCardJourneyHandler::new(
        state.runtime.boards(),
        state.runtime.card_artifacts(),
        state.runtime.card_review_reports(),
        state.runtime.card_rollouts(),
        state.runtime.agent_run_registry(),
    );
    let journey_before = journey_handler
        .handle(GetCardJourneyQuery { project_id: id.clone(), card_id: card_id.clone() })
        .await?;
    let previous_step = journey_before.current_step.as_str().to_owned();
    let target_step = body.step.clone();

    let hook_runner = ExecuteStageHooksHandler::new(
        state.runtime.stage_hooks(),
        state.runtime.stage_hook_executions(),
        state.runtime.stage_hook_runner(),
        orch_application::journal::use_cases::record_journal_entry::JournalWriteDeps::new(
            state.runtime.journal_entries(),
            state.runtime.usage_privacy_settings(),
            state.runtime.vault_secret_redaction(),
        ),
        state.runtime.projects(),
        state.runtime.worktrees(),
        state.runtime.clock(),
    );
    hook_runner
        .handle(ExecuteStageHooksQuery {
            project_id: id.clone(),
            card_id: card_id.clone(),
            stage: target_step.clone(),
            timing: HookTiming::PreStage,
        })
        .await?;

    let handler = TransitionCardJourneyStepHandler::new(state.runtime.boards());
    let out = handler
        .handle(TransitionCardJourneyStepQuery {
            project_id: id.clone(),
            card_id: card_id.clone(),
            step: body.step.clone(),
            reopen: body.reopen,
        })
        .await?;

    if !body.reopen && previous_step != target_step {
        let _ = hook_runner
            .handle(ExecuteStageHooksQuery {
                project_id: id.clone(),
                card_id: card_id.clone(),
                stage: previous_step,
                timing: HookTiming::PostStage,
            })
            .await;
    }

    if body.step == "implement" && !body.reopen {
        let materialize = MaterializeCardWorktreeHandler::new(
            state.runtime.projects(),
            state.runtime.worktree_specs(),
            state.runtime.worktrees(),
            state.runtime.worktree_git(),
            state.runtime.worktree_git_sync(),
        );
        let _ = materialize
            .handle(MaterializeCardWorktreeQuery {
                project_id: id.clone(),
                card_id: card_id.clone(),
            })
            .await;
    }
    let dispatch = DispatchAutomationEventHandler::new(
        state.runtime.event_triggers(),
        state.runtime.execute_automation_action_handler(),
    );
    let _ = dispatch
        .handle(DispatchAutomationEventQuery {
            event_kind: "card_step_transitioned".to_owned(),
            project_id: id,
            card_id: Some(card_id),
            stage: Some(target_step),
        })
        .await;
    Ok(Json(CardDto::from(&out.card)))
}

async fn board(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<BoardDto>, ApiError> {
    let handler = GetBoardHandler::new(state.runtime.projects(), state.runtime.boards());
    let out = handler.handle(GetBoardQuery { project_id: id }).await?;
    Ok(Json(BoardDto::from(out.board)))
}

#[derive(Deserialize)]
struct CreateCardBody {
    title: String,
    card_type: Option<String>,
    card_size: Option<String>,
    sprint_id: Option<String>,
    owner_handle: Option<String>,
    base_branch_override: Option<String>,
    base_override_reason: Option<String>,
}

async fn create_card(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<CreateCardBody>,
) -> Result<Json<CardDto>, ApiError> {
    let handler = CreateCardHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.card_spec_scaffolder(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(CreateCardQuery {
            project_id: id.clone(),
            title: body.title,
            card_type: body.card_type,
            card_size: body.card_size,
            sprint_id: body.sprint_id,
            owner_handle: body.owner_handle,
        })
        .await?;
    let ensure = EnsureCardWorktreeSpecHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.orch_project_config_reader(),
        state.runtime.worktree_specs(),
        state.runtime.git_workspace_inspector(),
    );
    ensure
        .handle(EnsureCardWorktreeSpecQuery {
            project_id: id,
            card_id: out.card.id().as_str().to_owned(),
            base_branch_override: body.base_branch_override,
            override_reason: body.base_override_reason,
        })
        .await?;
    Ok(Json(CardDto::from(out.card)))
}

#[derive(Deserialize)]
struct UpdateCardBody {
    title: String,
    description: Option<String>,
}

async fn update_card(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<UpdateCardBody>,
) -> Result<(), ApiError> {
    let handler = UpdateCardHandler::new(state.runtime.boards());
    handler
        .handle(UpdateCardQuery {
            project_id: id,
            card_id,
            title: body.title,
            description: body.description,
        })
        .await?;
    Ok(())
}

#[derive(Deserialize)]
struct MoveCardBody {
    status: String,
    force_override: Option<bool>,
}

async fn move_card(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<MoveCardBody>,
) -> Result<(), ApiError> {
    let handler = state.runtime.move_card_handler();
    handler
        .handle(MoveCardQuery {
            project_id: id.clone(),
            card_id: card_id.clone(),
            status: body.status,
            force_override: body.force_override.unwrap_or(false),
        })
        .await?;
    let dispatch = DispatchAutomationEventHandler::new(
        state.runtime.event_triggers(),
        state.runtime.execute_automation_action_handler(),
    );
    let _ = dispatch
        .handle(DispatchAutomationEventQuery {
            event_kind: "card_moved".to_owned(),
            project_id: id,
            card_id: Some(card_id),
            stage: None,
        })
        .await;
    Ok(())
}

async fn delete_card(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    let handler = DeleteCardHandler::new(state.runtime.boards());
    handler.handle(DeleteCardQuery { project_id: id, card_id }).await?;
    Ok(())
}
