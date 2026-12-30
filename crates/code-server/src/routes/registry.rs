use application::registry::use_cases::{
    AddRegistryHandler, AddRegistryQuery, ApplyRegistrySyncHandler, ApplyRegistrySyncQuery,
    GetRegistryOverviewHandler, GetRegistryOverviewQuery, ListRegistriesHandler,
    MaterializeRegistryHandler, MaterializeRegistryQuery, OverrideRegistryItemHandler,
    OverrideRegistryItemQuery, PinRegistryItemHandler, PinRegistryItemQuery,
    PreviewRegistrySyncHandler, PreviewRegistrySyncQuery, RemoveRegistryHandler,
    RemoveRegistryQuery, TrustRegistryExecutablesHandler, TrustRegistryExecutablesQuery,
};
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use contracts::registry::{RegistryDto, RegistryOverviewDto, SyncPreviewDto};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/registry", get(list_registries).post(add_registry))
        .route("/api/registry/{id}", axum::routing::delete(remove_registry))
        .route("/api/projects/{id}/registry", get(overview))
        .route("/api/projects/{id}/registry/sync/preview", post(preview_sync))
        .route("/api/projects/{id}/registry/sync/apply", post(apply_sync))
        .route("/api/projects/{id}/registry/pin", post(pin_item))
        .route("/api/projects/{id}/registry/override", post(override_item))
        .route("/api/projects/{id}/registry/trust", post(trust_executables))
        .route("/api/projects/{id}/registry/materialize", post(materialize))
}

#[derive(Deserialize)]
struct AddRegistryBody {
    name: Option<String>,
    url: String,
    git_ref: String,
    layer: String,
    project_id: Option<String>,
}

#[derive(Deserialize)]
struct ApplySyncBody {
    keep_pinned: bool,
    approve_executables: bool,
}

#[derive(Deserialize)]
struct PinBody {
    kind: String,
    slug: String,
}

#[derive(Deserialize)]
struct OverrideBody {
    kind: String,
    slug: String,
    description: Option<String>,
    body: Option<String>,
}

#[derive(Deserialize)]
struct TrustBody {
    hashes: Vec<String>,
}

async fn list_registries(
    State(state): State<AppState>,
) -> Result<Json<Vec<RegistryDto>>, ApiError> {
    let handler = ListRegistriesHandler::new(state.runtime.registry());
    let out = handler.handle().await?;
    Ok(Json(out.iter().map(RegistryDto::from).collect()))
}

async fn add_registry(
    State(state): State<AppState>,
    Json(body): Json<AddRegistryBody>,
) -> Result<Json<RegistryDto>, ApiError> {
    let handler = AddRegistryHandler::new(state.runtime.registry());
    let out = handler
        .handle(AddRegistryQuery {
            name: body.name.unwrap_or_default(),
            url: body.url,
            git_ref: body.git_ref,
            layer: body.layer,
            project_id: body.project_id.unwrap_or_default(),
        })
        .await?;
    Ok(Json(RegistryDto::from(&out)))
}

async fn remove_registry(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<()>, ApiError> {
    let handler = RemoveRegistryHandler::new(state.runtime.registry());
    handler.handle(RemoveRegistryQuery { registry_id: id, project_id: String::new() }).await?;
    Ok(Json(()))
}

async fn overview(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<RegistryOverviewDto>, ApiError> {
    let handler = GetRegistryOverviewHandler::new(state.runtime.registry());
    let out = handler.handle(GetRegistryOverviewQuery { project_id: id }).await?;
    Ok(Json(out.into()))
}

async fn preview_sync(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<SyncPreviewDto>, ApiError> {
    let handler = PreviewRegistrySyncHandler::new(state.runtime.registry());
    let out = handler.handle(PreviewRegistrySyncQuery { project_id: id }).await?;
    Ok(Json(out.into()))
}

async fn apply_sync(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<ApplySyncBody>,
) -> Result<Json<RegistryOverviewDto>, ApiError> {
    let handler = ApplyRegistrySyncHandler::new(state.runtime.registry());
    let out = handler
        .handle(ApplyRegistrySyncQuery {
            project_id: id,
            keep_pinned: body.keep_pinned,
            approve_executables: body.approve_executables,
        })
        .await?;
    Ok(Json(out.into()))
}

async fn pin_item(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<PinBody>,
) -> Result<Json<RegistryOverviewDto>, ApiError> {
    let handler = PinRegistryItemHandler::new(state.runtime.registry());
    handler
        .handle(PinRegistryItemQuery { project_id: id.clone(), kind: body.kind, slug: body.slug })
        .await?;
    overview(State(state), Path(id)).await
}

async fn override_item(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<OverrideBody>,
) -> Result<Json<RegistryOverviewDto>, ApiError> {
    let handler = OverrideRegistryItemHandler::new(state.runtime.registry());
    handler
        .handle(OverrideRegistryItemQuery {
            project_id: id.clone(),
            kind: body.kind,
            slug: body.slug,
            description: body.description,
            body: body.body,
        })
        .await?;
    overview(State(state), Path(id)).await
}

async fn trust_executables(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<TrustBody>,
) -> Result<Json<()>, ApiError> {
    let handler = TrustRegistryExecutablesHandler::new(state.runtime.registry());
    handler.handle(TrustRegistryExecutablesQuery { project_id: id, hashes: body.hashes }).await?;
    Ok(Json(()))
}

async fn materialize(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<RegistryOverviewDto>, ApiError> {
    let handler = MaterializeRegistryHandler::new(state.runtime.registry());
    handler.handle(MaterializeRegistryQuery { project_id: id.clone() }).await?;
    overview(State(state), Path(id)).await
}
