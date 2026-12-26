use axum::Json;
use axum::extract::{Path, State};
use orch_application::mcp::ports::{McpSignInApp, McpSignInWords};
use orch_application::mcp::use_cases::{
    BeginMcpSignInHandler, BeginMcpSignInQuery, CancelMcpSignInHandler, FinishMcpSignInHandler,
    FinishMcpSignInQuery, GetMcpSignInHandler, SignOutMcpServerHandler,
};
use orch_contracts::mcp::{McpSignInDto, McpSignInLandingDto, McpSignInRequestDto};

use super::scope_path::ServerPath;
use crate::routes::api_error::ApiError;
use crate::state::AppState;

fn written(text: Option<String>) -> Option<String> {
    text.map(|text| text.trim().to_owned()).filter(|text| !text.is_empty())
}

pub async fn begin(
    State(state): State<AppState>,
    Path(path): Path<ServerPath>,
    Json(body): Json<McpSignInRequestDto>,
) -> Result<Json<McpSignInDto>, ApiError> {
    let (scope, server_id) = path.parts();
    let client_secret = written(body.client_secret);
    let progress =
        BeginMcpSignInHandler::new(state.runtime.mcp_locator(), state.runtime.mcp_sign_in())
            .handle(BeginMcpSignInQuery {
                scope,
                server_id,
                app: written(body.client_id)
                    .map(|client_id| McpSignInApp { client_id, client_secret }),
                words: McpSignInWords {
                    done_title: body.done_title,
                    done_text: body.done_text,
                    failed_title: body.failed_title,
                    failed_text: body.failed_text,
                },
            })
            .await?;
    Ok(Json(McpSignInDto::from(progress)))
}

pub async fn progress(
    State(state): State<AppState>,
    Path(path): Path<ServerPath>,
) -> Result<Json<McpSignInDto>, ApiError> {
    let (scope, server_id) = path.parts();
    let progress =
        GetMcpSignInHandler::new(state.runtime.mcp_locator(), state.runtime.mcp_sign_in())
            .handle(scope, server_id)
            .await?;
    Ok(Json(McpSignInDto::from(progress)))
}

pub async fn finish(
    State(state): State<AppState>,
    Path(path): Path<ServerPath>,
    Json(body): Json<McpSignInLandingDto>,
) -> Result<(), ApiError> {
    let (scope, server_id) = path.parts();
    FinishMcpSignInHandler::new(state.runtime.mcp_locator(), state.runtime.mcp_sign_in())
        .handle(FinishMcpSignInQuery { scope, server_id, landed_on: body.address })
        .await?;
    Ok(())
}

pub async fn cancel(
    State(state): State<AppState>,
    Path(path): Path<ServerPath>,
) -> Result<(), ApiError> {
    let (scope, server_id) = path.parts();
    CancelMcpSignInHandler::new(state.runtime.mcp_locator(), state.runtime.mcp_sign_in())
        .handle(scope, server_id)
        .await?;
    Ok(())
}

pub async fn sign_out(
    State(state): State<AppState>,
    Path(path): Path<ServerPath>,
) -> Result<(), ApiError> {
    let runtime = &state.runtime;
    let (scope, server_id) = path.parts();
    SignOutMcpServerHandler::new(
        runtime.mcp_locator(),
        runtime.mcp_sessions(),
        runtime.mcp_checks(),
    )
    .handle(scope, server_id)
    .await?;
    Ok(())
}
