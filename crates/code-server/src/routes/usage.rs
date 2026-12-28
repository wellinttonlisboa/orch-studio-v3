use application::journal::use_cases::{
    GetJournalTelemetrySummaryHandler, GetJournalTelemetrySummaryQuery,
};
use application::settings::use_cases::{
    GetUsagePrivacySettingsHandler, GetUsagePrivacySettingsQuery,
    UpdateUsagePrivacySettingsHandler, UpdateUsagePrivacySettingsQuery,
};
use application::shared::ports::PortError;
use application::usage::use_cases::{
    AnswerCliHistoryCommand, AnswerCliHistoryHandler, GetPlanLimitsHandler, GetPlanLimitsQuery,
    GetUsageReportHandler, GetUsageReportQuery,
};
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};
use contracts::journal::JournalTelemetrySummaryDto;
use contracts::usage::{
    AnswerCliHistoryBody, PlanLimitsDto, UpdateUsagePrivacySettingsBody, UsagePrivacySettingsDto,
    UsageReportDto,
};
use domain::{ProjectId, UsagePeriod, UsageWindow};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/usage", get(get_report))
        .route("/api/usage/limits", get(get_limits))
        .route("/api/usage/history", put(answer_history))
        .route("/api/usage/privacy", get(get_privacy).put(update_privacy))
        .route("/api/usage/journal-telemetry", get(get_journal_telemetry))
}

#[derive(Deserialize)]
struct ReportQuery {
    period: String,
    project_id: Option<String>,
    /// Slugs with a comma between them. All of the CLIs without it.
    #[serde(default)]
    providers: String,
    #[serde(default)]
    fresh: bool,
}

#[derive(Deserialize)]
struct LimitsQuery {
    #[serde(default)]
    fresh: bool,
}

#[derive(Deserialize)]
struct WindowQuery {
    window: Option<String>,
    project_id: Option<String>,
    agent_profile_id: Option<String>,
    stage: Option<String>,
}

fn invalid(value: &str) -> ApiError {
    ApiError::from(PortError::invalid("request.invalid_value", value.to_owned()))
}

async fn get_report(
    State(state): State<AppState>,
    Query(query): Query<ReportQuery>,
) -> Result<Json<UsageReportDto>, ApiError> {
    let period = UsagePeriod::parse(&query.period).ok_or_else(|| invalid(&query.period))?;
    let project_id =
        query.project_id.map(ProjectId::new).transpose().map_err(PortError::rejected)?;
    let providers = query.providers.split(',').filter(|own| !own.is_empty());
    let providers = providers.map(str::to_owned).collect();
    let handler = GetUsageReportHandler::new(state.runtime.usage_report());
    let out = handler
        .handle(GetUsageReportQuery { period, project_id, providers, fresh: query.fresh })
        .await?;
    Ok(Json(UsageReportDto::from(&out)))
}

async fn get_limits(
    State(state): State<AppState>,
    Query(query): Query<LimitsQuery>,
) -> Result<Json<Vec<PlanLimitsDto>>, ApiError> {
    let handler = GetPlanLimitsHandler::new(state.runtime.plan_limits());
    let limits = handler.handle(GetPlanLimitsQuery { fresh: query.fresh }).await?;
    Ok(Json(limits.iter().map(PlanLimitsDto::from).collect()))
}

async fn answer_history(
    State(state): State<AppState>,
    Json(body): Json<AnswerCliHistoryBody>,
) -> Result<StatusCode, ApiError> {
    AnswerCliHistoryHandler::new(
        state.runtime.usage_privacy_settings(),
        state.runtime.cli_history(),
    )
    .handle(AnswerCliHistoryCommand { allowed: body.allowed })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_privacy(
    State(state): State<AppState>,
) -> Result<Json<UsagePrivacySettingsDto>, ApiError> {
    let handler = GetUsagePrivacySettingsHandler::new(state.runtime.usage_privacy_settings());
    let out = handler.handle(GetUsagePrivacySettingsQuery).await?;
    Ok(Json(UsagePrivacySettingsDto::from(&out.settings)))
}

async fn update_privacy(
    State(state): State<AppState>,
    Json(body): Json<UpdateUsagePrivacySettingsBody>,
) -> Result<Json<UsagePrivacySettingsDto>, ApiError> {
    let handler = UpdateUsagePrivacySettingsHandler::new(state.runtime.usage_privacy_settings());
    let settings =
        handler.handle(UpdateUsagePrivacySettingsQuery { settings: body.into() }).await?;
    Ok(Json(UsagePrivacySettingsDto::from(&settings)))
}

async fn get_journal_telemetry(
    State(state): State<AppState>,
    Query(query): Query<WindowQuery>,
) -> Result<Json<JournalTelemetrySummaryDto>, ApiError> {
    let raw = query.window.as_deref().unwrap_or("7d");
    let window = UsageWindow::parse(raw).ok_or_else(|| invalid(raw))?;
    let now = i64::try_from(state.runtime.clock().unix_millis())
        .map_err(|_| ApiError::from(PortError::Io("clock".to_owned())))?;
    let handler = GetJournalTelemetrySummaryHandler::new(state.runtime.journal_entries());
    let out = handler
        .handle(GetJournalTelemetrySummaryQuery {
            project_id: query.project_id,
            agent_profile_id: query.agent_profile_id,
            stage: query.stage,
            window,
            now_unix_ms: now,
        })
        .await?;
    Ok(Json(JournalTelemetrySummaryDto::from(&out.summary)))
}
