use crate::routes::api_error::ApiError;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use orch_application::mcp::use_cases::{
    AddMcpServerHandler, AddMcpServerQuery, ConnectMcpServersHandler, DeleteMcpServerHandler,
    DeleteMcpServerQuery, GetMcpRagExposureHandler, GetMcpRagExposureQuery, ListMcpServersHandler,
    ListMcpServersQuery, McpScopeInput, McpTransportInput, ProbeMcpServerHandler,
    ProbeMcpServerQuery, SetMcpRagExposureHandler, SetMcpRagExposureQuery, UpdateMcpServerHandler,
    UpdateMcpServerQuery,
};
use orch_application::vault::use_cases::ResolveAuthorizedSecretHandler;
use orch_contracts::mcp::{
    McpProbeResultDto, McpRagExposureDto, McpServerDto, McpServerInputDto, McpTransportDto,
};

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/mcp/servers", get(list_global).post(add_global))
        .route("/api/mcp/servers/{server_id}", post(update_global).delete(delete_global))
        .route("/api/mcp/probe", post(probe))
        .route("/api/projects/{id}/mcp/servers", get(list_project).post(add_project))
        .route(
            "/api/projects/{id}/mcp/servers/{server_id}",
            post(update_project).delete(delete_project),
        )
        .route("/api/projects/{id}/mcp/rag-exposure", get(get_exposure).post(set_exposure))
}

/// Wires the use case that hands MCP servers to agent runs.
pub(super) fn connect_servers(state: &AppState) -> ConnectMcpServersHandler<'_> {
    ConnectMcpServersHandler::new(
        state.runtime.mcp_servers(),
        ResolveAuthorizedSecretHandler::new(
            state.runtime.secret_store(),
            state.runtime.secret_metadata(),
        ),
    )
}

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

async fn list_global(State(state): State<AppState>) -> Result<Json<Vec<McpServerDto>>, ApiError> {
    list_inner(state, McpScopeInput { project_id: None }).await
}

async fn list_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<McpServerDto>>, ApiError> {
    list_inner(state, McpScopeInput { project_id: Some(id) }).await
}

async fn list_inner(
    state: AppState,
    scope: McpScopeInput,
) -> Result<Json<Vec<McpServerDto>>, ApiError> {
    let handler = ListMcpServersHandler::new(state.runtime.projects(), state.runtime.mcp_servers());
    let out = handler.handle(ListMcpServersQuery { scope }).await?;
    Ok(Json(out.servers.into_iter().map(McpServerDto::from).collect()))
}

async fn add_global(
    State(state): State<AppState>,
    Json(body): Json<McpServerInputDto>,
) -> Result<Json<McpServerDto>, ApiError> {
    add_inner(state, McpScopeInput { project_id: None }, body).await
}

async fn add_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<McpServerInputDto>,
) -> Result<Json<McpServerDto>, ApiError> {
    add_inner(state, McpScopeInput { project_id: Some(id) }, body).await
}

async fn add_inner(
    state: AppState,
    scope: McpScopeInput,
    body: McpServerInputDto,
) -> Result<Json<McpServerDto>, ApiError> {
    let handler = AddMcpServerHandler::new(state.runtime.projects(), state.runtime.mcp_servers());
    let out = handler
        .handle(AddMcpServerQuery {
            scope,
            server_id: body.id,
            display_name: body.display_name,
            transport: transport_input(&body.transport),
            enabled: body.enabled,
        })
        .await?;
    Ok(Json(McpServerDto::from(out.server)))
}

async fn update_global(
    State(state): State<AppState>,
    Path(server_id): Path<String>,
    Json(body): Json<McpServerInputDto>,
) -> Result<Json<McpServerDto>, ApiError> {
    update_inner(state, McpScopeInput { project_id: None }, server_id, body).await
}

async fn update_project(
    State(state): State<AppState>,
    Path((id, server_id)): Path<(String, String)>,
    Json(body): Json<McpServerInputDto>,
) -> Result<Json<McpServerDto>, ApiError> {
    update_inner(state, McpScopeInput { project_id: Some(id) }, server_id, body).await
}

async fn update_inner(
    state: AppState,
    scope: McpScopeInput,
    server_id: String,
    body: McpServerInputDto,
) -> Result<Json<McpServerDto>, ApiError> {
    let handler =
        UpdateMcpServerHandler::new(state.runtime.projects(), state.runtime.mcp_servers());
    let out = handler
        .handle(UpdateMcpServerQuery {
            scope,
            server_id,
            display_name: body.display_name,
            transport: transport_input(&body.transport),
            enabled: body.enabled,
        })
        .await?;
    Ok(Json(McpServerDto::from(out.server)))
}

async fn delete_global(
    State(state): State<AppState>,
    Path(server_id): Path<String>,
) -> Result<(), ApiError> {
    delete_inner(state, McpScopeInput { project_id: None }, server_id).await
}

async fn delete_project(
    State(state): State<AppState>,
    Path((id, server_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    delete_inner(state, McpScopeInput { project_id: Some(id) }, server_id).await
}

async fn delete_inner(
    state: AppState,
    scope: McpScopeInput,
    server_id: String,
) -> Result<(), ApiError> {
    let handler =
        DeleteMcpServerHandler::new(state.runtime.projects(), state.runtime.mcp_servers());
    handler.handle(DeleteMcpServerQuery { scope, server_id }).await?;
    Ok(())
}

async fn probe(
    State(state): State<AppState>,
    Json(body): Json<McpTransportDto>,
) -> Result<Json<McpProbeResultDto>, ApiError> {
    let handler = ProbeMcpServerHandler::new(state.runtime.mcp_probe());
    let out = handler.handle(ProbeMcpServerQuery { transport: transport_input(&body) }).await?;
    Ok(Json(McpProbeResultDto::from(out.result)))
}

async fn get_exposure(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<McpRagExposureDto>, ApiError> {
    let handler =
        GetMcpRagExposureHandler::new(state.runtime.projects(), state.runtime.mcp_rag_exposure());
    let out = handler.handle(GetMcpRagExposureQuery { project_id: id }).await?;
    Ok(Json(McpRagExposureDto::from(out.exposure)))
}

async fn set_exposure(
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
