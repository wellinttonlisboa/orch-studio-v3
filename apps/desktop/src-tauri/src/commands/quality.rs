//! Quality metrics Tauri IPC commands.

use orch_application::quality::use_cases::{
    GetCardQualitySummaryHandler, GetCardQualitySummaryQuery, GetGlobalQualitySummaryHandler,
    GetGlobalQualitySummaryQuery, GetProjectQualitySummaryHandler, GetProjectQualitySummaryQuery,
    ListGlobalSessionMetricsHandler, ListGlobalSessionMetricsQuery, ListSessionMetricsHandler,
    ListSessionMetricsQuery, RecordSessionMetricHandler, RecordSessionMetricQuery,
};
use orch_contracts::quality::{CardQualitySummaryDto, ProjectQualitySummaryDto, SessionMetricDto};

use super::{AppRuntime, CommandError};

/// Returns aggregated quality metrics across all projects.
#[tauri::command]
pub async fn get_global_quality_summary(
    state: tauri::State<'_, AppRuntime>,
) -> Result<ProjectQualitySummaryDto, CommandError> {
    let handler =
        GetGlobalQualitySummaryHandler::new(state.0.projects(), state.0.session_metrics());
    let out = handler.handle(GetGlobalQualitySummaryQuery).await.map_err(CommandError::port)?;
    Ok(ProjectQualitySummaryDto::from(out.summary))
}

/// Lists session metrics from every registered project.
#[tauri::command]
pub async fn list_global_session_metrics(
    state: tauri::State<'_, AppRuntime>,
) -> Result<Vec<SessionMetricDto>, CommandError> {
    let handler =
        ListGlobalSessionMetricsHandler::new(state.0.projects(), state.0.session_metrics());
    let out = handler.handle(ListGlobalSessionMetricsQuery).await.map_err(CommandError::port)?;
    Ok(out.items.into_iter().map(SessionMetricDto::from).collect())
}

/// Returns aggregated quality and cost metrics for a project.
#[tauri::command]
pub async fn get_project_quality_summary(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<ProjectQualitySummaryDto, CommandError> {
    let handler =
        GetProjectQualitySummaryHandler::new(state.0.projects(), state.0.session_metrics());
    let out = handler
        .handle(GetProjectQualitySummaryQuery { project_id })
        .await
        .map_err(CommandError::port)?;
    Ok(ProjectQualitySummaryDto::from(out.summary))
}

/// Lists recorded session metrics for a project.
#[tauri::command]
pub async fn list_session_metrics(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<Vec<SessionMetricDto>, CommandError> {
    let handler = ListSessionMetricsHandler::new(state.0.projects(), state.0.session_metrics());
    let out =
        handler.handle(ListSessionMetricsQuery { project_id }).await.map_err(CommandError::port)?;
    Ok(out.items.into_iter().map(SessionMetricDto::from).collect())
}

/// Appends a session metric record for a project.
#[tauri::command]
pub async fn record_session_metric(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    metric: SessionMetricDto,
) -> Result<SessionMetricDto, CommandError> {
    let handler = RecordSessionMetricHandler::new(
        state.0.projects(),
        state.0.session_metrics(),
        state.0.clock(),
    );
    let out = handler
        .handle(RecordSessionMetricQuery {
            project_id,
            card_id: metric.card_id,
            agent_kind_slug: metric.agent_kind_slug,
            input_tokens: metric.input_tokens,
            output_tokens: metric.output_tokens,
            cache_read_tokens: metric.cache_read_tokens,
            cost_usd: metric.cost_usd,
            gate_verdict: metric.gate_verdict,
            duration_ms: metric.duration_ms,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(SessionMetricDto::from(out.item))
}

/// Returns aggregated quality metrics for a single card.
#[tauri::command]
pub async fn get_card_quality_summary(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
) -> Result<CardQualitySummaryDto, CommandError> {
    let handler = GetCardQualitySummaryHandler::new(state.0.projects(), state.0.session_metrics());
    let out = handler
        .handle(GetCardQualitySummaryQuery { project_id, card_id })
        .await
        .map_err(CommandError::port)?;
    Ok(CardQualitySummaryDto::from(out.summary))
}
