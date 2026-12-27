use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use orch_application::quality::use_cases::{
    GetCardQualitySummaryHandler, GetCardQualitySummaryQuery, GetGlobalQualitySummaryHandler,
    GetGlobalQualitySummaryQuery, GetProjectQualitySummaryHandler, GetProjectQualitySummaryQuery,
    ListGlobalSessionMetricsHandler, ListGlobalSessionMetricsQuery, ListSessionMetricsHandler,
    ListSessionMetricsQuery, RecordSessionMetricHandler, RecordSessionMetricQuery,
};
use orch_contracts::quality::{CardQualitySummaryDto, ProjectQualitySummaryDto, SessionMetricDto};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/global/quality/summary", get(global_quality_summary))
        .route("/api/global/quality/metrics", get(global_list_metrics))
        .route("/api/projects/{id}/quality/summary", get(project_summary))
        .route("/api/projects/{id}/quality/metrics", get(list_metrics).post(record_metric))
        .route("/api/projects/{id}/cards/{card_id}/quality", get(card_summary))
}

async fn global_quality_summary(
    State(state): State<AppState>,
) -> Result<Json<ProjectQualitySummaryDto>, ApiError> {
    let handler = GetGlobalQualitySummaryHandler::new(
        state.runtime.projects(),
        state.runtime.session_metrics(),
    );
    let out = handler.handle(GetGlobalQualitySummaryQuery).await?;
    Ok(Json(ProjectQualitySummaryDto::from(out.summary)))
}

async fn global_list_metrics(
    State(state): State<AppState>,
) -> Result<Json<Vec<SessionMetricDto>>, ApiError> {
    let handler = ListGlobalSessionMetricsHandler::new(
        state.runtime.projects(),
        state.runtime.session_metrics(),
    );
    let out = handler.handle(ListGlobalSessionMetricsQuery).await?;
    Ok(Json(out.items.into_iter().map(SessionMetricDto::from).collect()))
}

#[derive(Deserialize)]
struct RecordMetricBody {
    card_id: Option<String>,
    agent_kind_slug: String,
    input_tokens: u64,
    output_tokens: u64,
    cache_read_tokens: u64,
    cost_usd: f64,
    gate_verdict: String,
    duration_ms: u64,
}

async fn project_summary(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ProjectQualitySummaryDto>, ApiError> {
    let handler = GetProjectQualitySummaryHandler::new(
        state.runtime.projects(),
        state.runtime.session_metrics(),
    );
    let out = handler.handle(GetProjectQualitySummaryQuery { project_id: id }).await?;
    Ok(Json(ProjectQualitySummaryDto::from(out.summary)))
}

async fn list_metrics(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<SessionMetricDto>>, ApiError> {
    let handler =
        ListSessionMetricsHandler::new(state.runtime.projects(), state.runtime.session_metrics());
    let out = handler.handle(ListSessionMetricsQuery { project_id: id }).await?;
    Ok(Json(out.items.into_iter().map(SessionMetricDto::from).collect()))
}

async fn record_metric(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Option<Json<RecordMetricBody>>,
) -> Result<Json<SessionMetricDto>, ApiError> {
    let body = body
        .ok_or_else(|| {
            ApiError(orch_application::shared::ports::PortError::invalid(
                "request.missing_field",
                "body",
            ))
        })?
        .0;
    let handler = RecordSessionMetricHandler::new(
        state.runtime.projects(),
        state.runtime.session_metrics(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(RecordSessionMetricQuery {
            project_id: id,
            card_id: body.card_id,
            agent_kind_slug: body.agent_kind_slug,
            input_tokens: body.input_tokens,
            output_tokens: body.output_tokens,
            cache_read_tokens: body.cache_read_tokens,
            cost_usd: body.cost_usd,
            gate_verdict: body.gate_verdict,
            duration_ms: body.duration_ms,
        })
        .await?;
    Ok(Json(SessionMetricDto::from(out.item)))
}

async fn card_summary(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<Json<CardQualitySummaryDto>, ApiError> {
    let handler = GetCardQualitySummaryHandler::new(
        state.runtime.projects(),
        state.runtime.session_metrics(),
    );
    let out = handler.handle(GetCardQualitySummaryQuery { project_id: id, card_id }).await?;
    Ok(Json(CardQualitySummaryDto::from(out.summary)))
}
