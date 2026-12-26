use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use orch_application::provider_usage::use_cases::{
    GetJournalTelemetrySummaryHandler, GetJournalTelemetrySummaryQuery,
    GetProviderUsageOverviewHandler, GetProviderUsageOverviewQuery,
};
use orch_application::settings::use_cases::{
    GetUsagePrivacySettingsHandler, GetUsagePrivacySettingsQuery,
    UpdateUsagePrivacySettingsHandler, UpdateUsagePrivacySettingsQuery,
};
use orch_contracts::provider_usage::{
    DailyUsagePointDto, JournalTelemetrySummaryDto, ProviderQuotaSnapshotDto,
    ProviderUsageOverviewDto, UpdateUsagePrivacySettingsBody, UsagePrivacySettingsDto,
};
use orch_domain::UsageWindow;
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v3/usage/privacy", get(get_privacy).put(update_privacy))
        .route("/api/v3/usage/overview", get(get_overview))
        .route("/api/v3/usage/journal-telemetry", get(get_journal_telemetry))
}

#[derive(Deserialize)]
struct WindowQuery {
    window: Option<String>,
    project_id: Option<String>,
    agent_profile_id: Option<String>,
    stage: Option<String>,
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
    let settings: orch_domain::UsagePrivacySettings = body.into();
    let handler = UpdateUsagePrivacySettingsHandler::new(state.runtime.usage_privacy_settings());
    handler.handle(UpdateUsagePrivacySettingsQuery { settings: settings.clone() }).await?;
    Ok(Json(UsagePrivacySettingsDto::from(&settings)))
}

async fn get_overview(
    State(state): State<AppState>,
    Query(query): Query<WindowQuery>,
) -> Result<Json<ProviderUsageOverviewDto>, ApiError> {
    let window = parse_window(query.window.as_deref())?;
    let now = i64::try_from(state.runtime.clock().unix_millis()).map_err(|_| {
        ApiError::from(orch_application::shared::ports::PortError::Validation("clock".into()))
    })?;
    let handler = GetProviderUsageOverviewHandler::new(
        state.runtime.journal_entries(),
        state.runtime.provider_usage_collector(),
    );
    let out = handler
        .handle(GetProviderUsageOverviewQuery {
            window,
            project_id: query.project_id,
            now_unix_ms: now,
        })
        .await?;
    Ok(Json(ProviderUsageOverviewDto {
        window: window.as_str().to_owned(),
        daily_series: out.daily_series.iter().map(DailyUsagePointDto::from).collect(),
        quota_snapshots: out.quota_snapshots.iter().map(ProviderQuotaSnapshotDto::from).collect(),
    }))
}

async fn get_journal_telemetry(
    State(state): State<AppState>,
    Query(query): Query<WindowQuery>,
) -> Result<Json<JournalTelemetrySummaryDto>, ApiError> {
    let window = parse_window(query.window.as_deref())?;
    let now = i64::try_from(state.runtime.clock().unix_millis()).map_err(|_| {
        ApiError::from(orch_application::shared::ports::PortError::Validation("clock".into()))
    })?;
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

fn parse_window(token: Option<&str>) -> Result<UsageWindow, ApiError> {
    let raw = token.unwrap_or("7d");
    UsageWindow::parse(raw).ok_or_else(|| {
        ApiError::from(orch_application::shared::ports::PortError::Validation(
            "invalid window".into(),
        ))
    })
}
