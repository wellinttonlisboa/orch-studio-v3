//! Read-model Tauri IPC commands.

use orch_application::read_model::use_cases::{
    GetReadModelStatusHandler, GetReadModelStatusQuery, RebuildReadModelHandler,
    RebuildReadModelQuery, SearchWorkspaceHandler, SearchWorkspaceQuery,
};
use orch_contracts::read_model::{ReadModelStatusDto, WorkspaceSearchHitDto};

use super::{AppRuntime, CommandError};

/// `GET /api/index/status` over IPC.
#[tauri::command]
pub async fn get_read_model_status(
    state: tauri::State<'_, AppRuntime>,
) -> Result<ReadModelStatusDto, CommandError> {
    let handler = GetReadModelStatusHandler::new(state.0.read_model_index());
    let out = handler.handle(GetReadModelStatusQuery).await.map_err(CommandError::port)?;
    Ok(ReadModelStatusDto::from(out.status))
}

/// `POST /api/index/rebuild` over IPC.
#[tauri::command]
pub async fn rebuild_read_model(
    state: tauri::State<'_, AppRuntime>,
    project_id: Option<String>,
) -> Result<ReadModelStatusDto, CommandError> {
    let handler = RebuildReadModelHandler::new(state.0.read_model_index(), state.0.projects());
    let out =
        handler.handle(RebuildReadModelQuery { project_id }).await.map_err(CommandError::port)?;
    Ok(ReadModelStatusDto::from(out.status))
}

/// `GET /api/search` over IPC.
#[tauri::command]
pub async fn search_workspace(
    state: tauri::State<'_, AppRuntime>,
    query: String,
    project_id: Option<String>,
    limit: Option<u32>,
) -> Result<Vec<WorkspaceSearchHitDto>, CommandError> {
    let handler = SearchWorkspaceHandler::new(state.0.read_model_index(), state.0.projects());
    let out = handler
        .handle(SearchWorkspaceQuery { query, project_id, limit: limit.unwrap_or(25) })
        .await
        .map_err(CommandError::port)?;
    Ok(out.hits.into_iter().map(Into::into).collect())
}
