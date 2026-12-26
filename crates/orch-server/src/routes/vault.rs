//! Vault metadata and status routes (PR-02).

use axum::extract::{Path, Query, State};
use axum::routing::{delete, get};
use axum::{Json, Router};
use orch_application::vault::use_cases::{
    DeleteSecretHandler, DeleteSecretQuery, GetVaultStatusHandler, GetVaultStatusQuery,
    ListSecretMetadataHandler, ListSecretMetadataQuery, UpsertSecretHandler, UpsertSecretQuery,
};
use orch_contracts::vault::{SecretMetadataDto, UpsertSecretBody, VaultStatusDto};
use orch_domain::{AgentProfileSlug, SecretKey, SecretScope, SecretVaultError};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v3/vault/secrets", get(list_secrets).put(upsert_secret).post(upsert_secret))
        .route("/api/v3/vault/secrets/{scope}/{key}", delete(delete_secret))
        .route("/api/v3/vault/status", get(vault_status))
}

#[derive(Debug, Deserialize)]
struct VaultListQuery {
    scope: String,
    project_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct VaultDeleteQuery {
    project_id: Option<String>,
}

fn parse_scope(scope: &str, project_id: Option<String>) -> Result<SecretScope, SecretVaultError> {
    SecretScope::from_route_tokens(scope, project_id.as_deref())
}

async fn list_secrets(
    State(state): State<AppState>,
    Query(query): Query<VaultListQuery>,
) -> Result<Json<Vec<SecretMetadataDto>>, ApiError> {
    let scope = parse_scope(&query.scope, query.project_id).map_err(|e| {
        ApiError(orch_application::shared::ports::PortError::Validation(e.to_string()))
    })?;
    let handler = ListSecretMetadataHandler::new(state.runtime.secret_metadata());
    let out = handler.handle(ListSecretMetadataQuery { scope }).await?;
    Ok(Json(out.items.into_iter().map(SecretMetadataDto::from).collect()))
}

async fn upsert_secret(
    State(state): State<AppState>,
    Json(body): Json<UpsertSecretBody>,
) -> Result<Json<SecretMetadataDto>, ApiError> {
    let scope = parse_scope(&body.scope, body.project_id).map_err(|e| {
        ApiError(orch_application::shared::ports::PortError::Validation(e.to_string()))
    })?;
    let key = SecretKey::new(body.key).map_err(|e| {
        ApiError(orch_application::shared::ports::PortError::Validation(e.to_string()))
    })?;
    let mut allowed = Vec::with_capacity(body.allowed_agent_profile_slugs.len());
    for slug in body.allowed_agent_profile_slugs {
        allowed.push(AgentProfileSlug::new(slug).map_err(|e| {
            ApiError(orch_application::shared::ports::PortError::Validation(e.to_string()))
        })?);
    }
    let handler = UpsertSecretHandler::new(
        state.runtime.secret_store(),
        state.runtime.secret_metadata(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(UpsertSecretQuery {
            scope,
            key,
            label: body.label,
            description: body.description,
            allowed_agent_profile_slugs: allowed,
            value: body.value.map(String::into_bytes),
        })
        .await?;
    Ok(Json(SecretMetadataDto::from(out.metadata)))
}

async fn delete_secret(
    State(state): State<AppState>,
    Path((scope_token, key_token)): Path<(String, String)>,
    Query(query): Query<VaultDeleteQuery>,
) -> Result<Json<()>, ApiError> {
    let scope = parse_scope(&scope_token, query.project_id).map_err(|e| {
        ApiError(orch_application::shared::ports::PortError::Validation(e.to_string()))
    })?;
    let key = SecretKey::new(key_token).map_err(|e| {
        ApiError(orch_application::shared::ports::PortError::Validation(e.to_string()))
    })?;
    let handler =
        DeleteSecretHandler::new(state.runtime.secret_store(), state.runtime.secret_metadata());
    handler.handle(DeleteSecretQuery { scope, key }).await?;
    Ok(Json(()))
}

async fn vault_status(State(state): State<AppState>) -> Json<VaultStatusDto> {
    let handler = GetVaultStatusHandler::new(state.runtime.secret_store());
    let out = handler.handle(GetVaultStatusQuery);
    Json(VaultStatusDto::from(out.backend_kind))
}
