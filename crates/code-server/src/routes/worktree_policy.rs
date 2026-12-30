use application::project::use_cases::add_additional_root::{
    AddAdditionalRootHandler, AddAdditionalRootQuery,
};
use application::project::use_cases::list_additional_roots::{
    ListAdditionalRootsHandler, ListAdditionalRootsQuery,
};
use application::project::use_cases::remove_additional_root::{
    RemoveAdditionalRootHandler, RemoveAdditionalRootQuery,
};
use application::worktree::use_cases::change_card_base_branch::{
    ChangeCardBaseBranchHandler, ChangeCardBaseBranchQuery,
};
use application::worktree::use_cases::ensure_card_worktree_spec::{
    EnsureCardWorktreeSpecHandler, EnsureCardWorktreeSpecQuery,
};
use application::worktree::use_cases::execute_assisted_exit::{
    ExecuteAssistedExitHandler, ExecuteAssistedExitQuery,
};
use application::worktree::use_cases::get_card_worktree_spec::{
    GetCardWorktreeSpecHandler, GetCardWorktreeSpecQuery,
};
use application::worktree::use_cases::get_worktree_drift::{
    GetWorktreeDriftHandler, GetWorktreeDriftQuery,
};
use application::worktree::use_cases::materialize_card_worktree::{
    MaterializeCardWorktreeHandler, MaterializeCardWorktreeQuery,
};
use application::worktree::use_cases::plan_assisted_exit::{
    PlanAssistedExitHandler, PlanAssistedExitQuery,
};
use application::worktree::use_cases::preview_change_card_base_branch::{
    PreviewChangeCardBaseBranchHandler, PreviewChangeCardBaseBranchQuery,
};
use application::worktree::use_cases::sync_worktree_with_base::{
    SyncWorktreeWithBaseHandler, SyncWorktreeWithBaseQuery,
};
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use contracts::project::AdditionalRootDto;
use contracts::worktree::{
    AssistedExitPlanDto, CardWorktreeSpecDto, PreviewBaseBranchChangeDto, SyncWorktreeOutcomeDto,
    WorktreeDriftStatusDto,
};
use serde::Deserialize;

fn default_read_only() -> bool {
    true
}

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/projects/{id}/cards/{card_id}/worktree-spec",
            get(get_worktree_spec).put(put_worktree_spec),
        )
        .route(
            "/api/projects/{id}/cards/{card_id}/worktree-spec/materialize",
            post(materialize_worktree),
        )
        .route("/api/projects/{id}/cards/{card_id}/worktree-drift", get(worktree_drift))
        .route("/api/projects/{id}/cards/{card_id}/worktree-sync", post(sync_worktree))
        .route("/api/projects/{id}/cards/{card_id}/change-base/preview", post(preview_change_base))
        .route("/api/projects/{id}/cards/{card_id}/change-base", post(change_base))
        .route("/api/projects/{id}/cards/{card_id}/assisted-exit/plan", get(assisted_exit_plan))
        .route(
            "/api/projects/{id}/cards/{card_id}/assisted-exit/execute",
            post(assisted_exit_execute),
        )
        .route(
            "/api/projects/{id}/workspace/additional-roots",
            get(list_additional_roots).post(add_additional_root),
        )
        .route(
            "/api/projects/{id}/workspace/additional-roots/{root_id}",
            axum::routing::delete(remove_additional_root),
        )
}

async fn get_worktree_spec(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<Json<Option<CardWorktreeSpecDto>>, ApiError> {
    let handler = GetCardWorktreeSpecHandler::new(state.runtime.worktree_specs());
    let out = handler.handle(GetCardWorktreeSpecQuery { project_id: id, card_id }).await?;
    Ok(Json(out.spec.map(CardWorktreeSpecDto::from)))
}

#[derive(Deserialize)]
struct PutWorktreeSpecBody {
    base_branch_override: Option<String>,
    override_reason: Option<String>,
}

async fn put_worktree_spec(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<PutWorktreeSpecBody>,
) -> Result<Json<CardWorktreeSpecDto>, ApiError> {
    let handler = EnsureCardWorktreeSpecHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.project_config_reader(),
        state.runtime.worktree_specs(),
        state.runtime.git_workspace_inspector(),
    );
    let out = handler
        .handle(EnsureCardWorktreeSpecQuery {
            project_id: id,
            card_id,
            base_branch_override: body.base_branch_override,
            override_reason: body.override_reason,
        })
        .await?;
    Ok(Json(CardWorktreeSpecDto::from(out.spec)))
}

async fn materialize_worktree(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<Json<CardWorktreeSpecDto>, ApiError> {
    let handler = MaterializeCardWorktreeHandler::new(
        state.runtime.projects(),
        state.runtime.worktree_specs(),
        state.runtime.worktrees(),
        state.runtime.worktree_git(),
        state.runtime.worktree_git_sync(),
    );
    let out = handler.handle(MaterializeCardWorktreeQuery { project_id: id, card_id }).await?;
    Ok(Json(CardWorktreeSpecDto::from(out.spec)))
}

async fn worktree_drift(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<Json<WorktreeDriftStatusDto>, ApiError> {
    let handler = GetWorktreeDriftHandler::new(
        state.runtime.projects(),
        state.runtime.worktree_specs(),
        state.runtime.worktree_git_sync(),
    );
    let out = handler.handle(GetWorktreeDriftQuery { project_id: id, card_id }).await?;
    Ok(Json(WorktreeDriftStatusDto::from(out.drift)))
}

#[derive(Deserialize)]
struct SyncWorktreeBody {
    mode: String,
}

async fn sync_worktree(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<SyncWorktreeBody>,
) -> Result<Json<SyncWorktreeOutcomeDto>, ApiError> {
    let handler = SyncWorktreeWithBaseHandler::new(
        state.runtime.projects(),
        state.runtime.worktree_specs(),
        state.runtime.worktree_git_sync(),
    );
    let out = handler
        .handle(SyncWorktreeWithBaseQuery { project_id: id, card_id, mode: body.mode })
        .await?;
    Ok(Json(SyncWorktreeOutcomeDto::from(out.outcome)))
}

#[derive(Deserialize)]
struct PreviewChangeBaseBody {
    new_base_branch: String,
}

async fn preview_change_base(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<PreviewChangeBaseBody>,
) -> Result<Json<PreviewBaseBranchChangeDto>, ApiError> {
    let handler = PreviewChangeCardBaseBranchHandler::new(
        state.runtime.projects(),
        state.runtime.worktree_specs(),
        state.runtime.worktree_git_sync(),
    );
    let out = handler
        .handle(PreviewChangeCardBaseBranchQuery {
            project_id: id,
            card_id,
            new_base_branch: body.new_base_branch,
        })
        .await?;
    Ok(Json(PreviewBaseBranchChangeDto::from(out.preview)))
}

#[derive(Deserialize)]
struct ChangeBaseBody {
    new_base_branch: String,
    override_reason: Option<String>,
}

async fn change_base(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<ChangeBaseBody>,
) -> Result<Json<CardWorktreeSpecDto>, ApiError> {
    let handler = ChangeCardBaseBranchHandler::new(
        state.runtime.projects(),
        state.runtime.worktree_specs(),
        state.runtime.worktree_git_sync(),
    );
    let out = handler
        .handle(ChangeCardBaseBranchQuery {
            project_id: id,
            card_id,
            new_base_branch: body.new_base_branch,
            override_reason: body.override_reason,
        })
        .await?;
    Ok(Json(CardWorktreeSpecDto::from(out.spec)))
}

async fn assisted_exit_plan(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<Json<AssistedExitPlanDto>, ApiError> {
    let handler = PlanAssistedExitHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.worktree_specs(),
        state.runtime.worktree_git_sync(),
    );
    let out = handler.handle(PlanAssistedExitQuery { project_id: id, card_id }).await?;
    Ok(Json(AssistedExitPlanDto::from(out.plan)))
}

#[derive(Deserialize)]
struct AssistedExitExecuteBody {
    title: Option<String>,
}

async fn assisted_exit_execute(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<AssistedExitExecuteBody>,
) -> Result<Json<AssistedExitPlanDto>, ApiError> {
    let handler = ExecuteAssistedExitHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.worktree_specs(),
        state.runtime.worktree_git_sync(),
    );
    let out = handler
        .handle(ExecuteAssistedExitQuery { project_id: id, card_id, title: body.title })
        .await?;
    Ok(Json(AssistedExitPlanDto::from(out.plan)))
}

async fn list_additional_roots(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<AdditionalRootDto>>, ApiError> {
    let handler =
        ListAdditionalRootsHandler::new(state.runtime.projects(), state.runtime.additional_roots());
    let out = handler.handle(ListAdditionalRootsQuery { project_id: id }).await?;
    Ok(Json(out.roots.into_iter().map(AdditionalRootDto::from).collect()))
}

#[derive(Deserialize)]
struct AddAdditionalRootBody {
    id: String,
    label: String,
    path: String,
    #[serde(default = "default_read_only")]
    read_only: bool,
    overlay_mode: String,
}

async fn add_additional_root(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<AddAdditionalRootBody>,
) -> Result<Json<AdditionalRootDto>, ApiError> {
    let handler =
        AddAdditionalRootHandler::new(state.runtime.projects(), state.runtime.additional_roots());
    let out = handler
        .handle(AddAdditionalRootQuery {
            project_id: id,
            id: body.id,
            label: body.label,
            path: body.path,
            read_only: body.read_only,
            overlay_mode: body.overlay_mode,
        })
        .await?;
    Ok(Json(AdditionalRootDto::from(out.root)))
}

async fn remove_additional_root(
    State(state): State<AppState>,
    Path((id, root_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    let handler = RemoveAdditionalRootHandler::new(
        state.runtime.projects(),
        state.runtime.additional_roots(),
    );
    handler.handle(RemoveAdditionalRootQuery { project_id: id, root_id }).await?;
    Ok(())
}
