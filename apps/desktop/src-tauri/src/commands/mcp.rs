//! MCP Tauri IPC commands.
#![allow(missing_docs)]

use orch_application::mcp::use_cases::{
    AddMcpServerHandler, AddMcpServerQuery, DeleteMcpServerHandler, DeleteMcpServerQuery,
    GetMcpRagExposureHandler, GetMcpRagExposureQuery, ListMcpServersHandler, ListMcpServersQuery,
    McpScopeInput, McpTransportInput, ProbeMcpServerHandler, ProbeMcpServerQuery,
    SetMcpRagExposureHandler, SetMcpRagExposureQuery, UpdateMcpServerHandler, UpdateMcpServerQuery,
};
use orch_contracts::mcp::{
    McpProbeResultDto, McpRagExposureDto, McpServerDto, McpServerInputDto, McpTransportDto,
};

use super::{AppRuntime, CommandError};

fn transport_input(dto: &McpTransportDto) -> McpTransportInput {
    McpTransportInput {
        kind: dto.kind.clone(),
        command: dto.command.clone(),
        args: dto.args.clone(),
        env: dto.env.clone(),
        url: dto.url.clone(),
        headers: dto.headers.clone(),
    }
}

#[tauri::command]
pub async fn list_mcp_servers(
    state: tauri::State<'_, AppRuntime>,
    project_id: Option<String>,
) -> Result<Vec<McpServerDto>, CommandError> {
    let out = ListMcpServersHandler::new(state.0.projects(), state.0.mcp_servers())
        .handle(ListMcpServersQuery { scope: McpScopeInput { project_id } })
        .await
        .map_err(CommandError::port)?;
    Ok(out.servers.into_iter().map(McpServerDto::from).collect())
}

#[tauri::command]
pub async fn add_mcp_server(
    state: tauri::State<'_, AppRuntime>,
    project_id: Option<String>,
    input: McpServerInputDto,
) -> Result<McpServerDto, CommandError> {
    let out = AddMcpServerHandler::new(state.0.projects(), state.0.mcp_servers())
        .handle(AddMcpServerQuery {
            scope: McpScopeInput { project_id },
            server_id: input.id,
            display_name: input.display_name,
            transport: transport_input(&input.transport),
            enabled: input.enabled,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(McpServerDto::from(out.server))
}

#[tauri::command]
pub async fn update_mcp_server(
    state: tauri::State<'_, AppRuntime>,
    project_id: Option<String>,
    server_id: String,
    input: McpServerInputDto,
) -> Result<McpServerDto, CommandError> {
    let out = UpdateMcpServerHandler::new(state.0.projects(), state.0.mcp_servers())
        .handle(UpdateMcpServerQuery {
            scope: McpScopeInput { project_id },
            server_id,
            display_name: input.display_name,
            transport: transport_input(&input.transport),
            enabled: input.enabled,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(McpServerDto::from(out.server))
}

#[tauri::command]
pub async fn delete_mcp_server(
    state: tauri::State<'_, AppRuntime>,
    project_id: Option<String>,
    server_id: String,
) -> Result<(), CommandError> {
    DeleteMcpServerHandler::new(state.0.projects(), state.0.mcp_servers())
        .handle(DeleteMcpServerQuery {
            scope: McpScopeInput { project_id },
            server_id,
        })
        .await
        .map_err(CommandError::port)
}

#[tauri::command]
pub async fn probe_mcp_server(
    state: tauri::State<'_, AppRuntime>,
    transport: McpTransportDto,
) -> Result<McpProbeResultDto, CommandError> {
    let out = ProbeMcpServerHandler::new(state.0.mcp_probe())
        .handle(ProbeMcpServerQuery { transport: transport_input(&transport) })
        .await
        .map_err(CommandError::port)?;
    Ok(McpProbeResultDto::from(out.result))
}

#[tauri::command]
pub async fn get_mcp_rag_exposure(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<McpRagExposureDto, CommandError> {
    let out =
        GetMcpRagExposureHandler::new(state.0.projects(), state.0.mcp_rag_exposure())
            .handle(GetMcpRagExposureQuery { project_id })
            .await
            .map_err(CommandError::port)?;
    Ok(McpRagExposureDto::from(out.exposure))
}

#[tauri::command]
pub async fn set_mcp_rag_exposure(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    exposure: McpRagExposureDto,
) -> Result<McpRagExposureDto, CommandError> {
    let out =
        SetMcpRagExposureHandler::new(state.0.projects(), state.0.mcp_rag_exposure())
            .handle(SetMcpRagExposureQuery {
                project_id,
                expose_rag_search: exposure.expose_rag_search,
                expose_rag_status: exposure.expose_rag_status,
                expose_knowledge_list: exposure.expose_knowledge_list,
            })
            .await
            .map_err(CommandError::port)?;
    Ok(McpRagExposureDto::from(out.exposure))
}