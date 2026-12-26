use axum::Json;
use axum::extract::{Path, State};
use orch_application::mcp::use_cases::{AddCatalogMcpServerHandler, AddCatalogMcpServerQuery};
use orch_contracts::mcp::{McpCatalogAddDto, McpCatalogEntryDto, McpServerDto};

use super::scope_path::ScopePath;
use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub async fn list(State(state): State<AppState>) -> Json<Vec<McpCatalogEntryDto>> {
    Json(state.runtime.mcp_catalog().entries().iter().map(McpCatalogEntryDto::from).collect())
}

pub async fn add(
    State(state): State<AppState>,
    Path(path): Path<ScopePath>,
    Json(body): Json<McpCatalogAddDto>,
) -> Result<Json<McpServerDto>, ApiError> {
    let runtime = &state.runtime;
    let query = AddCatalogMcpServerQuery {
        scope: path.scope(),
        entry_id: body.entry_id,
        values: body.values,
    };
    let server = AddCatalogMcpServerHandler::new(
        runtime.mcp_catalog(),
        runtime.mcp_locator(),
        runtime.mcp_vault(),
    )
    .handle(query)
    .await?;
    Ok(Json(McpServerDto::from(server)))
}
