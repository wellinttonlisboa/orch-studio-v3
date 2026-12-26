use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use orch_application::doctor::use_cases::export_support_bundle::{
    ExportSupportBundleDeps, ExportSupportBundleHandler, ExportSupportBundleQuery,
};
use orch_contracts::settings::SupportBundleDto;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/v3/support-bundle", get(support_bundle))
}

async fn support_bundle(State(state): State<AppState>) -> Result<Json<SupportBundleDto>, ApiError> {
    let handler = ExportSupportBundleHandler::new(ExportSupportBundleDeps {
        config_dir: state.runtime.config_dir().to_path_buf(),
        environment: state.runtime.environment(),
        agents: state.runtime.agents(),
        agent_store: state.runtime.agent_store(),
        agent_profiles: state.runtime.agent_profiles(),
        projects: state.runtime.projects(),
        worktrees: state.runtime.worktrees(),
        journal: state.runtime.journal_entries(),
        vault_redaction: state.runtime.vault_secret_redaction(),
        config_disk_usage: state.runtime.config_disk_usage(),
        inspector: state.runtime.workspace_inspector(),
        git_inspector: state.runtime.git_workspace_inspector(),
        project_config: state.runtime.orch_project_config_reader(),
        clock: state.runtime.clock(),
    });
    let out = handler.handle(ExportSupportBundleQuery).await?;
    Ok(Json(SupportBundleDto::from(out.bundle)))
}
