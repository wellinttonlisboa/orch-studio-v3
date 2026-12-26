use axum::extract::{Query, State};
use axum::routing::{delete, get};
use axum::{Json, Router};
use orch_application::board::use_cases::delete_label_group::{
    DeleteLabelGroupHandler, DeleteLabelGroupQuery,
};
use orch_application::board::use_cases::list_label_groups::{
    ListLabelGroupsHandler, ListLabelGroupsQuery,
};
use orch_application::board::use_cases::upsert_label_group::{
    LabelDraft, UpsertLabelGroupHandler, UpsertLabelGroupQuery,
};
use orch_contracts::board::{LabelGroupDto, UpsertLabelGroupBody};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

#[derive(Deserialize)]
struct LabelScopeQuery {
    project_id: Option<String>,
}

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v3/label-groups", get(list_label_groups).put(upsert_label_group))
        .route("/api/v3/label-groups/{id}", delete(delete_label_group))
}

async fn list_label_groups(
    State(state): State<AppState>,
    Query(query): Query<LabelScopeQuery>,
) -> Result<Json<Vec<LabelGroupDto>>, ApiError> {
    let handler = ListLabelGroupsHandler::new(state.runtime.label_groups());
    let out = handler.handle(ListLabelGroupsQuery { project_id: query.project_id }).await?;
    Ok(Json(out.groups.iter().map(LabelGroupDto::from).collect()))
}

async fn upsert_label_group(
    State(state): State<AppState>,
    Json(body): Json<UpsertLabelGroupBody>,
) -> Result<Json<LabelGroupDto>, ApiError> {
    let handler = UpsertLabelGroupHandler::new(state.runtime.label_groups());
    handler
        .handle(UpsertLabelGroupQuery {
            id: body.id.clone(),
            name: body.name.clone(),
            project_id: body.project_id.clone(),
            ordinal: body.ordinal,
            labels: body
                .labels
                .into_iter()
                .map(|label| LabelDraft { id: label.id, name: label.name, swatch: label.swatch })
                .collect(),
        })
        .await?;
    let listed = ListLabelGroupsHandler::new(state.runtime.label_groups())
        .handle(ListLabelGroupsQuery { project_id: body.project_id })
        .await?;
    let group = listed.groups.into_iter().find(|group| group.id().as_str() == body.id).ok_or_else(
        || {
            ApiError(orch_application::shared::ports::PortError::Validation(
                "label group not found after upsert".to_owned(),
            ))
        },
    )?;
    Ok(Json(LabelGroupDto::from(&group)))
}

async fn delete_label_group(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
    Query(query): Query<LabelScopeQuery>,
) -> Result<(), ApiError> {
    let handler = DeleteLabelGroupHandler::new(state.runtime.label_groups());
    handler.handle(DeleteLabelGroupQuery { id, project_id: query.project_id }).await?;
    Ok(())
}
