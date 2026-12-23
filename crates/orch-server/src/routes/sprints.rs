use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use orch_application::sprints::use_cases::compute_sprint_report::{
    ComputeSprintReportHandler, ComputeSprintReportQuery,
};
use orch_application::sprints::use_cases::create_sprint::{CreateSprintHandler, CreateSprintQuery};
use orch_application::sprints::use_cases::delete_sprint::{DeleteSprintHandler, DeleteSprintQuery};
use orch_application::sprints::use_cases::get_sprint::{GetSprintHandler, GetSprintQuery};
use orch_application::sprints::use_cases::link_sprint_card::{
    LinkSprintCardHandler, LinkSprintCardQuery,
};
use orch_application::sprints::use_cases::list_sprints::{ListSprintsHandler, ListSprintsQuery};
use orch_application::sprints::use_cases::unlink_sprint_card::{
    UnlinkSprintCardHandler, UnlinkSprintCardQuery,
};
use orch_application::sprints::use_cases::update_sprint::{UpdateSprintHandler, UpdateSprintQuery};
use orch_contracts::sprints::{SprintDto, SprintReportDto};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/sprints", get(list_project_sprints).post(create_project_sprint))
        .route(
            "/api/projects/{id}/sprints/{sprint_id}",
            get(get_project_sprint).put(update_project_sprint).delete(delete_project_sprint),
        )
        .route("/api/projects/{id}/sprints/{sprint_id}/link", post(link_project_card))
        .route("/api/projects/{id}/sprints/{sprint_id}/unlink", post(unlink_project_card))
        .route("/api/projects/{id}/sprints/{sprint_id}/report", get(project_sprint_report))
        .route("/api/sprints/global", get(list_global_sprints).post(create_global_sprint))
        .route(
            "/api/sprints/global/{sprint_id}",
            get(get_global_sprint).put(update_global_sprint).delete(delete_global_sprint),
        )
        .route("/api/sprints/global/{sprint_id}/link", post(link_global_card))
        .route("/api/sprints/global/{sprint_id}/unlink", post(unlink_global_card))
        .route("/api/sprints/global/{sprint_id}/report", get(global_sprint_report))
}

#[derive(Deserialize)]
struct SprintBody {
    name: String,
    goal: String,
    start_date_unix_ms: i64,
    end_date_unix_ms: Option<i64>,
}

#[derive(Deserialize)]
struct UpdateSprintBody {
    name: String,
    goal: String,
    start_date_unix_ms: i64,
    end_date_unix_ms: Option<i64>,
    status: Option<String>,
}

#[derive(Deserialize)]
struct LinkCardBody {
    card_project_id: String,
    card_id: String,
}

async fn list_project_sprints(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<SprintDto>>, ApiError> {
    let handler = ListSprintsHandler::new(state.runtime.sprints());
    let out = handler
        .handle(ListSprintsQuery { scope_kind: "project".into(), project_id: Some(id) })
        .await?;
    Ok(Json(out.sprints.into_iter().map(SprintDto::from).collect()))
}

async fn create_project_sprint(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<SprintBody>,
) -> Result<Json<SprintDto>, ApiError> {
    let handler = CreateSprintHandler::new(
        state.runtime.projects(),
        state.runtime.sprints(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(CreateSprintQuery {
            scope_kind: "project".into(),
            project_id: Some(id),
            name: body.name,
            goal: body.goal,
            start_date_unix_ms: body.start_date_unix_ms,
            end_date_unix_ms: body.end_date_unix_ms,
        })
        .await?;
    Ok(Json(SprintDto::from(out.sprint)))
}

async fn get_project_sprint(
    State(state): State<AppState>,
    Path((id, sprint_id)): Path<(String, String)>,
) -> Result<Json<SprintDto>, ApiError> {
    let handler = GetSprintHandler::new(state.runtime.sprints());
    let out = handler
        .handle(GetSprintQuery { scope_kind: "project".into(), project_id: Some(id), sprint_id })
        .await?;
    Ok(Json(SprintDto::from(out.sprint)))
}

async fn update_project_sprint(
    State(state): State<AppState>,
    Path((id, sprint_id)): Path<(String, String)>,
    Json(body): Json<UpdateSprintBody>,
) -> Result<(), ApiError> {
    let handler = UpdateSprintHandler::new(state.runtime.sprints(), state.runtime.clock());
    handler
        .handle(UpdateSprintQuery {
            scope_kind: "project".into(),
            project_id: Some(id),
            sprint_id,
            name: body.name,
            goal: body.goal,
            start_date_unix_ms: body.start_date_unix_ms,
            end_date_unix_ms: body.end_date_unix_ms,
            status: body.status,
        })
        .await?;
    Ok(())
}

async fn delete_project_sprint(
    State(state): State<AppState>,
    Path((id, sprint_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    let handler = DeleteSprintHandler::new(state.runtime.sprints());
    handler
        .handle(DeleteSprintQuery { scope_kind: "project".into(), project_id: Some(id), sprint_id })
        .await?;
    Ok(())
}

async fn link_project_card(
    State(state): State<AppState>,
    Path((id, sprint_id)): Path<(String, String)>,
    Json(body): Json<LinkCardBody>,
) -> Result<(), ApiError> {
    let handler = LinkSprintCardHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.sprints(),
        state.runtime.clock(),
    );
    handler
        .handle(LinkSprintCardQuery {
            scope_kind: "project".into(),
            project_id: Some(id),
            sprint_id,
            card_project_id: body.card_project_id,
            card_id: body.card_id,
        })
        .await?;
    Ok(())
}

async fn unlink_project_card(
    State(state): State<AppState>,
    Path((id, sprint_id)): Path<(String, String)>,
    Json(body): Json<LinkCardBody>,
) -> Result<(), ApiError> {
    let handler = UnlinkSprintCardHandler::new(state.runtime.sprints(), state.runtime.clock());
    handler
        .handle(UnlinkSprintCardQuery {
            scope_kind: "project".into(),
            project_id: Some(id),
            sprint_id,
            card_project_id: body.card_project_id,
            card_id: body.card_id,
        })
        .await?;
    Ok(())
}

async fn project_sprint_report(
    State(state): State<AppState>,
    Path((id, sprint_id)): Path<(String, String)>,
) -> Result<Json<SprintReportDto>, ApiError> {
    let handler = ComputeSprintReportHandler::new(state.runtime.boards(), state.runtime.sprints());
    let out = handler
        .handle(ComputeSprintReportQuery {
            scope_kind: "project".into(),
            project_id: Some(id),
            sprint_id,
        })
        .await?;
    Ok(Json(SprintReportDto::from(out.report)))
}

async fn list_global_sprints(
    State(state): State<AppState>,
) -> Result<Json<Vec<SprintDto>>, ApiError> {
    let handler = ListSprintsHandler::new(state.runtime.sprints());
    let out =
        handler.handle(ListSprintsQuery { scope_kind: "global".into(), project_id: None }).await?;
    Ok(Json(out.sprints.into_iter().map(SprintDto::from).collect()))
}

async fn create_global_sprint(
    State(state): State<AppState>,
    Json(body): Json<SprintBody>,
) -> Result<Json<SprintDto>, ApiError> {
    let handler = CreateSprintHandler::new(
        state.runtime.projects(),
        state.runtime.sprints(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(CreateSprintQuery {
            scope_kind: "global".into(),
            project_id: None,
            name: body.name,
            goal: body.goal,
            start_date_unix_ms: body.start_date_unix_ms,
            end_date_unix_ms: body.end_date_unix_ms,
        })
        .await?;
    Ok(Json(SprintDto::from(out.sprint)))
}

async fn get_global_sprint(
    State(state): State<AppState>,
    Path(sprint_id): Path<String>,
) -> Result<Json<SprintDto>, ApiError> {
    let handler = GetSprintHandler::new(state.runtime.sprints());
    let out = handler
        .handle(GetSprintQuery { scope_kind: "global".into(), project_id: None, sprint_id })
        .await?;
    Ok(Json(SprintDto::from(out.sprint)))
}

async fn update_global_sprint(
    State(state): State<AppState>,
    Path(sprint_id): Path<String>,
    Json(body): Json<UpdateSprintBody>,
) -> Result<(), ApiError> {
    let handler = UpdateSprintHandler::new(state.runtime.sprints(), state.runtime.clock());
    handler
        .handle(UpdateSprintQuery {
            scope_kind: "global".into(),
            project_id: None,
            sprint_id,
            name: body.name,
            goal: body.goal,
            start_date_unix_ms: body.start_date_unix_ms,
            end_date_unix_ms: body.end_date_unix_ms,
            status: body.status,
        })
        .await?;
    Ok(())
}

async fn delete_global_sprint(
    State(state): State<AppState>,
    Path(sprint_id): Path<String>,
) -> Result<(), ApiError> {
    let handler = DeleteSprintHandler::new(state.runtime.sprints());
    handler
        .handle(DeleteSprintQuery { scope_kind: "global".into(), project_id: None, sprint_id })
        .await?;
    Ok(())
}

async fn link_global_card(
    State(state): State<AppState>,
    Path(sprint_id): Path<String>,
    Json(body): Json<LinkCardBody>,
) -> Result<(), ApiError> {
    let handler = LinkSprintCardHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.sprints(),
        state.runtime.clock(),
    );
    handler
        .handle(LinkSprintCardQuery {
            scope_kind: "global".into(),
            project_id: None,
            sprint_id,
            card_project_id: body.card_project_id,
            card_id: body.card_id,
        })
        .await?;
    Ok(())
}

async fn unlink_global_card(
    State(state): State<AppState>,
    Path(sprint_id): Path<String>,
    Json(body): Json<LinkCardBody>,
) -> Result<(), ApiError> {
    let handler = UnlinkSprintCardHandler::new(state.runtime.sprints(), state.runtime.clock());
    handler
        .handle(UnlinkSprintCardQuery {
            scope_kind: "global".into(),
            project_id: None,
            sprint_id,
            card_project_id: body.card_project_id,
            card_id: body.card_id,
        })
        .await?;
    Ok(())
}

async fn global_sprint_report(
    State(state): State<AppState>,
    Path(sprint_id): Path<String>,
) -> Result<Json<SprintReportDto>, ApiError> {
    let handler = ComputeSprintReportHandler::new(state.runtime.boards(), state.runtime.sprints());
    let out = handler
        .handle(ComputeSprintReportQuery {
            scope_kind: "global".into(),
            project_id: None,
            sprint_id,
        })
        .await?;
    Ok(Json(SprintReportDto::from(out.report)))
}
