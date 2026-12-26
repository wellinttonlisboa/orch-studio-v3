use axum::Json;
use axum::extract::{Path, State};
use orch_application::mcp::use_cases::{
    AddMcpServerHandler, AddMcpServerQuery, CheckMcpServerHandler, CheckMcpServerQuery,
    DeleteMcpServerHandler, DeleteMcpServerQuery, KeepMcpServerSecretHandler,
    KeepMcpServerSecretQuery, ListMcpServersHandler, ListMcpServersQuery, McpSecretInput,
    McpTransportInput, SetMcpServerEnabledHandler, SetMcpServerEnabledQuery,
    SetMcpToolAllowedHandler, SetMcpToolAllowedQuery, UpdateMcpServerHandler, UpdateMcpServerQuery,
};
use orch_contracts::mcp::{
    McpProbeResultDto, McpSecretInputDto, McpServerDto, McpServerInputDto, McpServerOverviewDto,
    McpServerSwitchDto, McpToolSwitchDto, McpTransportDto,
};

use super::scope_path::{ScopePath, ServerPath};
use crate::routes::api_error::ApiError;
use crate::state::AppState;

fn transport_input(dto: McpTransportDto) -> McpTransportInput {
    McpTransportInput {
        kind: dto.kind,
        command: dto.command,
        args: dto.args,
        env: dto.env,
        url: dto.url,
        headers: dto.headers,
    }
}

fn secret_input(dto: McpSecretInputDto) -> McpSecretInput {
    McpSecretInput { entry: dto.entry, value: dto.value }
}

pub async fn list(
    State(state): State<AppState>,
    Path(path): Path<ScopePath>,
) -> Result<Json<Vec<McpServerOverviewDto>>, ApiError> {
    let runtime = &state.runtime;
    let out = ListMcpServersHandler::new(
        runtime.mcp_locator(),
        runtime.mcp_vault(),
        runtime.mcp_checks(),
        runtime.mcp_sessions(),
    )
    .handle(ListMcpServersQuery { scope: path.scope() })
    .await?;
    Ok(Json(out.servers.into_iter().map(McpServerOverviewDto::from).collect()))
}

pub async fn add(
    State(state): State<AppState>,
    Path(path): Path<ScopePath>,
    Json(body): Json<McpServerInputDto>,
) -> Result<Json<McpServerDto>, ApiError> {
    let out = AddMcpServerHandler::new(state.runtime.mcp_locator(), state.runtime.mcp_vault())
        .handle(AddMcpServerQuery {
            scope: path.scope(),
            server_id: body.id,
            display_name: body.display_name,
            transport: transport_input(body.transport),
            secrets: body.secrets.into_iter().map(secret_input).collect(),
            enabled: body.enabled,
        })
        .await?;
    Ok(Json(McpServerDto::from(out.server)))
}

pub async fn update(
    State(state): State<AppState>,
    Path(path): Path<ServerPath>,
    Json(body): Json<McpServerInputDto>,
) -> Result<Json<McpServerDto>, ApiError> {
    let runtime = &state.runtime;
    let (scope, server_id) = path.parts();
    let out = UpdateMcpServerHandler::new(
        runtime.mcp_locator(),
        runtime.mcp_vault(),
        runtime.mcp_checks(),
    )
    .handle(UpdateMcpServerQuery {
        scope,
        server_id,
        display_name: body.display_name,
        transport: transport_input(body.transport),
        secrets: body.secrets.into_iter().map(secret_input).collect(),
        enabled: body.enabled,
    })
    .await?;
    Ok(Json(McpServerDto::from(out.server)))
}

pub async fn delete(
    State(state): State<AppState>,
    Path(path): Path<ServerPath>,
) -> Result<(), ApiError> {
    let runtime = &state.runtime;
    let (scope, server_id) = path.parts();
    DeleteMcpServerHandler::new(runtime.mcp_locator(), runtime.mcp_vault(), runtime.mcp_checks())
        .handle(DeleteMcpServerQuery { scope, server_id })
        .await?;
    Ok(())
}

pub async fn check(
    State(state): State<AppState>,
    Path(path): Path<ServerPath>,
) -> Result<Json<McpProbeResultDto>, ApiError> {
    let runtime = &state.runtime;
    let (scope, server_id) = path.parts();
    let out = CheckMcpServerHandler::new(
        runtime.mcp_locator(),
        runtime.mcp_resolver(),
        runtime.mcp_probe(),
        runtime.mcp_checks(),
        runtime.clock(),
    )
    .handle(CheckMcpServerQuery { scope, server_id })
    .await?;
    Ok(Json(McpProbeResultDto::new(&out.check.result, out.server.tool_policy())))
}

pub async fn set_enabled(
    State(state): State<AppState>,
    Path(path): Path<ServerPath>,
    Json(body): Json<McpServerSwitchDto>,
) -> Result<(), ApiError> {
    let (scope, server_id) = path.parts();
    SetMcpServerEnabledHandler::new(state.runtime.mcp_locator())
        .handle(SetMcpServerEnabledQuery { scope, server_id, enabled: body.enabled })
        .await?;
    Ok(())
}

pub async fn set_tool(
    State(state): State<AppState>,
    Path(path): Path<ServerPath>,
    Json(body): Json<McpToolSwitchDto>,
) -> Result<(), ApiError> {
    let (scope, server_id) = path.parts();
    SetMcpToolAllowedHandler::new(state.runtime.mcp_locator(), state.runtime.mcp_checks())
        .handle(SetMcpToolAllowedQuery { scope, server_id, tool: body.tool, allowed: body.allowed })
        .await?;
    Ok(())
}

pub async fn keep_secret(
    State(state): State<AppState>,
    Path(path): Path<ServerPath>,
    Json(body): Json<McpSecretInputDto>,
) -> Result<(), ApiError> {
    let runtime = &state.runtime;
    let (scope, server_id) = path.parts();
    KeepMcpServerSecretHandler::new(
        runtime.mcp_locator(),
        runtime.mcp_vault(),
        runtime.mcp_checks(),
    )
    .handle(KeepMcpServerSecretQuery { scope, server_id, secret: secret_input(body) })
    .await?;
    Ok(())
}
