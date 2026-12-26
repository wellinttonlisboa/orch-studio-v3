use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use orch_application::agent_profile::use_cases::{
    ListProviderModelCatalogHandler, ListProviderModelCatalogQuery,
};
use orch_contracts::agent_profile::ProviderModelCatalogDto;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/v3/providers/models", get(list_provider_models))
}

async fn list_provider_models(
    State(state): State<AppState>,
) -> Result<Json<Vec<ProviderModelCatalogDto>>, ApiError> {
    let handler = ListProviderModelCatalogHandler::new(state.runtime.provider_model_catalog());
    let out = handler.handle(ListProviderModelCatalogQuery).await?;
    Ok(Json(out.items.into_iter().map(ProviderModelCatalogDto::from).collect()))
}
