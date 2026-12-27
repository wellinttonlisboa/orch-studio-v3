use application::mcp::use_cases::{SearchMcpRegistryHandler, SearchMcpRegistryQuery};
use axum::Json;
use axum::extract::{Query, State};
use contracts::mcp::McpRegistryPageDto;
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct Search {
    text: String,
    from: Option<String>,
}

pub async fn search(
    State(state): State<AppState>,
    Query(asked): Query<Search>,
) -> Result<Json<McpRegistryPageDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = SearchMcpRegistryHandler::new(
        runtime.mcp_registry(),
        runtime.mcp_catalog(),
        runtime.local_programs(),
    );
    let query = SearchMcpRegistryQuery { text: asked.text, from: asked.from };
    Ok(Json(McpRegistryPageDto::from(handler.handle(query).await?)))
}
