use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use orch_application::agent::use_cases::inspect_agent_hooks::{
    InspectAgentHooksHandler, InspectAgentHooksQuery,
};
use orch_application::agent::use_cases::install_agent_hooks::{
    InstallAgentHooksHandler, InstallAgentHooksQuery,
};
use orch_application::agent::use_cases::list_installed_agents::{
    ListInstalledAgentsHandler, ListInstalledAgentsQuery,
};
use orch_application::agent::use_cases::remove_agent_hooks::{
    RemoveAgentHooksHandler, RemoveAgentHooksQuery,
};
use orch_application::agent::use_cases::rescan_installed_agents::{
    RescanInstalledAgentsHandler, RescanInstalledAgentsQuery,
};
use orch_application::agent::use_cases::sync_agent_rules::{
    SyncAgentRulesHandler, SyncAgentRulesQuery,
};
use orch_contracts::agent::{
    AgentHookEntryDto, HookInstallReportDto, InstalledAgentsSnapshotDto, RuleSyncReportDto,
};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/agents/detected", get(agents_detected))
        .route("/api/agents/rescan", post(agents_rescan))
        .route("/api/projects/{id}/agents/sync-rules", post(sync_agent_rules))
        .route("/api/projects/{id}/agents/hooks", get(inspect_agent_hooks))
        .route("/api/projects/{id}/agents/hooks/install", post(install_agent_hooks))
        .route("/api/projects/{id}/agents/hooks/remove", post(remove_agent_hooks))
}

async fn agents_detected(
    State(state): State<AppState>,
) -> Result<Json<InstalledAgentsSnapshotDto>, ApiError> {
    let handler = ListInstalledAgentsHandler::new(state.runtime.agent_store());
    let out = handler.handle(ListInstalledAgentsQuery).await?;
    Ok(Json(InstalledAgentsSnapshotDto::from(out.snapshot)))
}

async fn agents_rescan(
    State(state): State<AppState>,
) -> Result<Json<InstalledAgentsSnapshotDto>, ApiError> {
    let handler = RescanInstalledAgentsHandler::new(state.runtime.agent_store());
    let out = handler.handle(RescanInstalledAgentsQuery).await?;
    Ok(Json(InstalledAgentsSnapshotDto::from(out.snapshot)))
}

#[derive(Debug, Deserialize)]
struct SyncRulesBody {
    agent_kind: Option<String>,
}

async fn sync_agent_rules(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Option<Json<SyncRulesBody>>,
) -> Result<Json<RuleSyncReportDto>, ApiError> {
    let agent_kind = body.and_then(|Json(body)| body.agent_kind);
    let handler = SyncAgentRulesHandler::new(
        state.runtime.projects(),
        state.runtime.agents(),
        state.runtime.agent_store(),
        state.runtime.canonical_rules(),
    );
    let out = handler.handle(SyncAgentRulesQuery { project_id: id, agent_kind }).await?;
    Ok(Json(RuleSyncReportDto::from(out.report)))
}

#[derive(Debug, Deserialize)]
struct HooksBody {
    agent_kind: Option<String>,
}

async fn inspect_agent_hooks(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(agent_kind): Query<HooksBody>,
) -> Result<Json<Vec<AgentHookEntryDto>>, ApiError> {
    let handler = InspectAgentHooksHandler::new(
        state.runtime.projects(),
        state.runtime.agents(),
        state.runtime.agent_store(),
    );
    let out = handler
        .handle(InspectAgentHooksQuery { project_id: id, agent_kind: agent_kind.agent_kind })
        .await?;
    Ok(Json(
        out.entries
            .into_iter()
            .map(|entry| AgentHookEntryDto {
                kind: entry.kind().as_str().to_owned(),
                files: entry
                    .files()
                    .iter()
                    .map(|f| orch_contracts::agent::InstalledHookFileDto {
                        relative_path: f.relative_path().to_owned(),
                        action: f.action().as_str().to_owned(),
                    })
                    .collect(),
                installed: entry.installed(),
                errors: entry.errors().to_vec(),
            })
            .collect(),
    ))
}

async fn install_agent_hooks(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Option<Json<HooksBody>>,
) -> Result<Json<HookInstallReportDto>, ApiError> {
    let agent_kind = body.and_then(|Json(body)| body.agent_kind);
    let handler = InstallAgentHooksHandler::new(
        state.runtime.projects(),
        state.runtime.agents(),
        state.runtime.agent_store(),
    );
    let out = handler.handle(InstallAgentHooksQuery { project_id: id, agent_kind }).await?;
    Ok(Json(HookInstallReportDto::from(out.report)))
}

async fn remove_agent_hooks(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Option<Json<HooksBody>>,
) -> Result<Json<HookInstallReportDto>, ApiError> {
    let agent_kind = body.and_then(|Json(body)| body.agent_kind);
    let handler = RemoveAgentHooksHandler::new(
        state.runtime.projects(),
        state.runtime.agents(),
        state.runtime.agent_store(),
    );
    let out = handler.handle(RemoveAgentHooksQuery { project_id: id, agent_kind }).await?;
    Ok(Json(HookInstallReportDto::from(out.report)))
}
