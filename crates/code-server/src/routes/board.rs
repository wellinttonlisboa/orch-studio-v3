use application::board::use_cases::create_card::{CreateCardHandler, CreateCardQuery};
use application::board::use_cases::delete_card::{DeleteCardHandler, DeleteCardQuery};
use application::board::use_cases::get_board::{GetBoardHandler, GetBoardQuery};
use application::board::use_cases::get_board_projection::{
    GetBoardProjectionHandler, GetBoardProjectionQuery,
};
use application::board::use_cases::get_card_journey::{GetCardJourneyHandler, GetCardJourneyQuery};
use application::board::use_cases::get_card_pipeline::{
    GetCardPipelineHandler, GetCardPipelineQuery,
};
use application::board::use_cases::transition_card_stage::{
    TransitionCardStageHandler, TransitionCardStageQuery,
};
use application::board::use_cases::update_card::{UpdateCardHandler, UpdateCardQuery};
use application::worktree::use_cases::detect_merged_card_worktrees::DetectMergedCardWorktreesQuery;
use application::worktree::use_cases::provision_card_worktree::ProvisionCardWorktreeQuery;
use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use contracts::board::{
    BoardDto, BoardProjectionDto, CardDto, CardJourneyDto, CardPipelineDto, TransitionCardStageBody,
};
use domain::Card;
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/board", get(board))
        .route("/api/projects/{id}/cards", post(create_card))
        .route("/api/projects/{id}/cards/{card_id}", put(update_card).delete(delete_card))
        .route("/api/projects/{id}/board/projection", get(board_projection))
        .route("/api/projects/{id}/cards/{card_id}/journey", get(card_journey))
        .route("/api/projects/{id}/cards/{card_id}/pipeline", get(card_pipeline))
        .route("/api/projects/{id}/cards/{card_id}/journey/transition", post(transition_card_stage))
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
        state.runtime.card_situations(),
        state.runtime.label_groups(),
    );
    let out = handler
        .handle(GetBoardProjectionQuery {
            project_id: id.clone(),
            group_by: params.group_by,
            ownership: params.ownership,
            search: params.search,
            label_id: params.label_id,
            viewer_handle: params.viewer_handle,
        })
        .await?;
    let _ = state
        .runtime
        .detect_merged_card_worktrees()
        .handle(DetectMergedCardWorktreesQuery { project_id: id })
        .await;
    Ok(Json(BoardProjectionDto::from(out)))
}

async fn card_journey(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<Json<CardJourneyDto>, ApiError> {
    let _ = state
        .runtime
        .provision_card_worktree()
        .handle(ProvisionCardWorktreeQuery {
            project_id: id.clone(),
            card_id: card_id.clone(),
            base_branch_override: None,
            override_reason: None,
            force_materialize: true,
        })
        .await;
    let handler =
        GetCardJourneyHandler::new(state.runtime.boards(), state.runtime.card_situations());
    let out = handler.handle(GetCardJourneyQuery { project_id: id, card_id }).await?;
    Ok(Json(CardJourneyDto::from(out)))
}

async fn card_pipeline(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<Json<CardPipelineDto>, ApiError> {
    let handler = GetCardPipelineHandler::new(
        state.runtime.boards(),
        state.runtime.card_situations(),
        state.runtime.agent_run_history(),
        state.runtime.card_rollouts(),
        state.runtime.clock(),
    );
    let out = handler.handle(GetCardPipelineQuery { project_id: id, card_id }).await?;
    Ok(Json(CardPipelineDto::from(out)))
}

async fn transition_card_stage(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<TransitionCardStageBody>,
) -> Result<Json<CardDto>, ApiError> {
    let handler =
        TransitionCardStageHandler::new(state.runtime.boards(), state.runtime.card_stage_change());
    let out = handler
        .handle(TransitionCardStageQuery { project_id: id, card_id, stage: body.stage })
        .await?;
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
    description: Option<String>,
    card_size: Option<String>,
    #[serde(default)]
    label_ids: Vec<String>,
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
        state.runtime.clock(),
    );
    let out = handler
        .handle(CreateCardQuery {
            project_id: id.clone(),
            title: body.title,
            description: body.description,
            card_size: body.card_size,
            sprint_id: body.sprint_id,
            owner_handle: body.owner_handle,
            label_ids: body.label_ids,
        })
        .await?;
    let base = (body.base_branch_override, body.base_override_reason);
    ensure_worktree_spec(&state, id, &out.card, base).await?;
    Ok(Json(CardDto::from(out.card)))
}

/// Decides the branch and the folder of a new card. `base` is another base branch, and why.
pub(super) async fn ensure_worktree_spec(
    state: &AppState,
    project_id: String,
    card: &Card,
    (base_branch_override, override_reason): (Option<String>, Option<String>),
) -> Result<(), ApiError> {
    state
        .runtime
        .provision_card_worktree()
        .handle(ProvisionCardWorktreeQuery {
            project_id,
            card_id: card.id().as_str().to_owned(),
            base_branch_override,
            override_reason,
            force_materialize: false,
        })
        .await?;
    Ok(())
}

#[derive(Deserialize)]
struct UpdateCardBody {
    title: String,
    description: Option<String>,
    card_size: Option<String>,
    label_ids: Option<Vec<String>>,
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
            card_size: body.card_size,
            label_ids: body.label_ids,
        })
        .await?;
    Ok(())
}

async fn delete_card(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    let handler = DeleteCardHandler::new(state.runtime.boards(), state.runtime.card_issues());
    handler.handle(DeleteCardQuery { project_id: id, card_id }).await?;
    Ok(())
}
