use application::mcp::use_cases::{
    GetMcpKnowledgeExposureHandler, GetMcpKnowledgeExposureQuery, SetMcpKnowledgeExposureHandler,
    SetMcpKnowledgeExposureQuery,
};
use axum::Json;
use axum::extract::{Path, State};
use contracts::mcp::McpKnowledgeExposureDto;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub async fn get(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<McpKnowledgeExposureDto>, ApiError> {
    let handler = GetMcpKnowledgeExposureHandler::new(
        state.runtime.projects(),
        state.runtime.mcp_knowledge_exposure(),
    );
    let out = handler.handle(GetMcpKnowledgeExposureQuery { project_id: id }).await?;
    Ok(Json(McpKnowledgeExposureDto::from(out.exposure)))
}

pub async fn set(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<McpKnowledgeExposureDto>,
) -> Result<Json<McpKnowledgeExposureDto>, ApiError> {
    let handler = SetMcpKnowledgeExposureHandler::new(
        state.runtime.projects(),
        state.runtime.mcp_knowledge_exposure(),
    );
    let out = handler
        .handle(SetMcpKnowledgeExposureQuery {
            project_id: id,
            search: body.search,
            list: body.list,
        })
        .await?;
    Ok(Json(McpKnowledgeExposureDto::from(out.exposure)))
}
