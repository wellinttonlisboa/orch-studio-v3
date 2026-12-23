use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use orch_application::agent::use_cases::list_installed_agents::{
    ListInstalledAgentsHandler, ListInstalledAgentsQuery,
};
use orch_application::agent::use_cases::rescan_installed_agents::{
    RescanInstalledAgentsHandler, RescanInstalledAgentsQuery,
};
use orch_application::agent::use_cases::sync_agent_rules::{
    SyncAgentRulesHandler, SyncAgentRulesQuery,
};
use orch_contracts::agent::{InstalledAgentsSnapshotDto, RuleSyncReportDto};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/agents/detected", get(agents_detected))
        .route("/api/agents/rescan", post(agents_rescan))
        .route("/api/projects/{id}/agents/sync-rules", post(sync_agent_rules))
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
