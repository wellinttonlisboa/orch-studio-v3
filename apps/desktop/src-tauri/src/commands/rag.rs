//! RAG Tauri IPC commands.
#![allow(missing_docs)]

use orch_application::rag::use_cases::{
    CreateStandaloneRagProjectHandler, CreateStandaloneRagProjectQuery, GetRagStatusHandler,
    GetRagStatusQuery, ReindexProjectRagHandler, ReindexProjectRagQuery, SearchProjectRagHandler,
    SearchProjectRagQuery, UpdateRagConfigHandler, UpdateRagConfigQuery,
};
use orch_contracts::rag::{
    CreateStandaloneRagProjectInputDto, CreateStandaloneRagProjectResultDto, RagConfigDto,
    RagIndexStatusDto, RagSearchHitDto, RagStatusDto, UpdateRagConfigInputDto,
};

use super::{AppRuntime, CommandError};

#[tauri::command]
pub async fn create_standalone_rag_project(
    state: tauri::State<'_, AppRuntime>,
    input: CreateStandaloneRagProjectInputDto,
) -> Result<CreateStandaloneRagProjectResultDto, CommandError> {
    let out = CreateStandaloneRagProjectHandler::new(
        state.0.projects(),
        state.0.workspace(),
        state.0.standalone_rag_workspace(),
        state.0.project_initializer(),
        state.0.rag(),
        state.0.clock(),
    )
    .handle(CreateStandaloneRagProjectQuery {
        parent_path: input.parent_path,
        folder_name: input.folder_name,
        display_name: input.display_name,
        init_git: input.init_git,
    })
    .await
    .map_err(CommandError::port)?;
    Ok(CreateStandaloneRagProjectResultDto::from(out))
}

#[tauri::command]
pub async fn get_rag_status(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<RagStatusDto, CommandError> {
    let out = GetRagStatusHandler::new(state.0.projects(), state.0.rag())
        .handle(GetRagStatusQuery { project_id })
        .await
        .map_err(CommandError::port)?;
    Ok(RagStatusDto::from(out))
}

#[tauri::command]
pub async fn update_rag_config(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    input: UpdateRagConfigInputDto,
) -> Result<RagConfigDto, CommandError> {
    let out = UpdateRagConfigHandler::new(state.0.projects(), state.0.rag())
        .handle(UpdateRagConfigQuery {
            project_id,
            enabled: input.enabled,
            chunk_size: input.chunk_size,
            chunk_overlap: input.chunk_overlap,
            include_globs: input.include_globs,
            exclude_globs: input.exclude_globs,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(RagConfigDto::from(out.config))
}

#[tauri::command]
pub async fn reindex_project_rag(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<RagIndexStatusDto, CommandError> {
    let out = ReindexProjectRagHandler::new(state.0.projects(), state.0.rag(), state.0.rag_index())
        .handle(ReindexProjectRagQuery { project_id })
        .await
        .map_err(CommandError::port)?;
    Ok(RagIndexStatusDto::from(out.status))
}

#[tauri::command]
pub async fn search_project_rag(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    query: String,
    limit: u32,
) -> Result<Vec<RagSearchHitDto>, CommandError> {
    let out = SearchProjectRagHandler::new(state.0.projects(), state.0.rag(), state.0.rag_index())
        .handle(SearchProjectRagQuery { project_id, query, limit })
        .await
        .map_err(CommandError::port)?;
    Ok(out.hits.into_iter().map(RagSearchHitDto::from).collect())
}
