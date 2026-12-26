use axum::Json;
use axum::extract::{Path, State};
use orch_application::mcp::use_cases::{
    GetMcpRagExposureHandler, GetMcpRagExposureQuery, SetMcpRagExposureHandler,
    SetMcpRagExposureQuery,
};
use orch_contracts::mcp::McpRagExposureDto;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub async fn get(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<McpRagExposureDto>, ApiError> {
    let handler =
        GetMcpRagExposureHandler::new(state.runtime.projects(), state.runtime.mcp_rag_exposure());
    let out = handler.handle(GetMcpRagExposureQuery { project_id: id }).await?;
    Ok(Json(McpRagExposureDto::from(out.exposure)))
}

pub async fn set(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<McpRagExposureDto>,
) -> Result<Json<McpRagExposureDto>, ApiError> {
    let handler =
        SetMcpRagExposureHandler::new(state.runtime.projects(), state.runtime.mcp_rag_exposure());
    let out = handler
        .handle(SetMcpRagExposureQuery {
            project_id: id,
            expose_rag_search: body.expose_rag_search,
            expose_rag_status: body.expose_rag_status,
            expose_knowledge_list: body.expose_knowledge_list,
        })
        .await?;
    Ok(Json(McpRagExposureDto::from(out.exposure)))
}
