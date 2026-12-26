use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use orch_application::journal::use_cases::get_journal_entry::{
    GetJournalEntryHandler, GetJournalEntryQuery,
};
use orch_application::journal::use_cases::list_journal_entries::{
    ListJournalEntriesHandler, ListJournalEntriesQuery,
};
use orch_application::journal::use_cases::record_journal_entry::{
    RecordJournalEntryHandler, RecordJournalEntryQuery,
};
use orch_contracts::journal::JournalEntryDto;
use orch_domain::CardJourneyStep;
use orch_domain::{CardId, CliProviderId, ProjectId, TerminalScope, TerminalSessionId};
use orch_domain::{
    JournalActorKind, JournalEntryId, JournalEntryRecord, JournalEntryStatus, JournalSource,
};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/journal/entries", get(list_entries).post(record_entry))
        .route("/api/journal/entries/{id}", get(get_entry))
}

#[derive(Deserialize)]
struct ListJournalQuery {
    search: Option<String>,
    #[serde(default)]
    project_ids: Vec<String>,
    #[serde(default)]
    card_ids: Vec<String>,
    actor_kind: Option<String>,
    #[serde(default)]
    sources: Vec<String>,
    cli_provider: Option<String>,
    agent_profile_id: Option<String>,
    stage: Option<String>,
    window: Option<String>,
    now_unix_ms: Option<i64>,
    sort: Option<String>,
    limit: Option<usize>,
    offset: Option<usize>,
}

async fn list_entries(
    State(state): State<AppState>,
    Query(query): Query<ListJournalQuery>,
) -> Result<Json<Vec<JournalEntryDto>>, ApiError> {
    let now_unix_ms = if query.window.is_some() && query.now_unix_ms.is_none() {
        Some(i64::try_from(state.runtime.clock().unix_millis()).map_err(|_| {
            ApiError::from(orch_application::shared::ports::PortError::Validation("clock".into()))
        })?)
    } else {
        query.now_unix_ms
    };
    let handler = ListJournalEntriesHandler::new(state.runtime.journal_entries());
    let out = handler
        .handle(ListJournalEntriesQuery {
            search: query.search,
            project_ids: query.project_ids,
            card_ids: query.card_ids,
            actor_kind: query.actor_kind,
            sources: query.sources,
            cli_provider: query.cli_provider,
            agent_profile_id: query.agent_profile_id,
            stage: query.stage,
            window: query.window,
            now_unix_ms,
            sort: query.sort,
            limit: query.limit,
            offset: query.offset,
        })
        .await?;
    Ok(Json(out.entries.into_iter().map(Into::into).collect()))
}

async fn get_entry(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<JournalEntryDto>, ApiError> {
    let handler = GetJournalEntryHandler::new(state.runtime.journal_entries());
    let out = handler.handle(GetJournalEntryQuery { entry_id: id }).await?;
    Ok(Json(JournalEntryDto::from(out.entry)))
}

#[derive(Deserialize)]
struct RecordJournalBody {
    id: String,
    source: String,
    actor_kind: String,
    actor_name: String,
    command_or_title: String,
    working_directory: String,
    git_branch: Option<String>,
    cli_provider: Option<String>,
    scope: Option<String>,
    project_id: Option<String>,
    card_id: Option<String>,
    terminal_id: Option<String>,
    agent_profile_id: Option<String>,
    stage: Option<String>,
    status: String,
    exit_code: Option<i32>,
    duration_ms: Option<i64>,
    cost_usd: Option<f64>,
    cost_usd_micros: Option<u64>,
    input_tokens: Option<i64>,
    output_tokens: Option<i64>,
    cache_read_tokens: Option<i64>,
    output_summary: Option<String>,
    created_at_unix_ms: i64,
}

async fn record_entry(
    State(state): State<AppState>,
    Json(body): Json<RecordJournalBody>,
) -> Result<Json<JournalEntryDto>, ApiError> {
    let record = map_record(body).map_err(ApiError::from)?;
    let handler = RecordJournalEntryHandler::new(
        state.runtime.journal_entries(),
        state.runtime.usage_privacy_settings(),
        state.runtime.vault_secret_redaction(),
    );
    let out = handler.handle(RecordJournalEntryQuery { record }).await?;
    Ok(Json(JournalEntryDto::from(out.entry)))
}

fn map_record(
    body: RecordJournalBody,
) -> Result<JournalEntryRecord, orch_application::shared::ports::PortError> {
    use orch_application::shared::ports::PortError;
    let source = JournalSource::parse(&body.source)
        .ok_or_else(|| PortError::Validation("invalid source".into()))?;
    let actor_kind = JournalActorKind::parse(&body.actor_kind)
        .ok_or_else(|| PortError::Validation("invalid actor_kind".into()))?;
    let status = JournalEntryStatus::parse(&body.status)
        .ok_or_else(|| PortError::Validation("invalid status".into()))?;
    Ok(JournalEntryRecord {
        id: JournalEntryId::new(body.id).map_err(|e| PortError::Validation(e.to_string()))?,
        source,
        actor_kind,
        actor_name: body.actor_name,
        command_or_title: body.command_or_title,
        working_directory: body.working_directory,
        git_branch: body.git_branch,
        cli_provider: body
            .cli_provider
            .map(|raw| CliProviderId::new(raw).map_err(|e| PortError::Validation(e.to_string())))
            .transpose()?,
        scope: body
            .scope
            .map(|raw| {
                TerminalScope::parse(&raw)
                    .ok_or_else(|| PortError::Validation("invalid scope".into()))
            })
            .transpose()?,
        project_id: body
            .project_id
            .map(|raw| ProjectId::new(raw).map_err(|e| PortError::Validation(e.to_string())))
            .transpose()?,
        card_id: body
            .card_id
            .map(|raw| CardId::new(raw).map_err(|e| PortError::Validation(e.to_string())))
            .transpose()?,
        terminal_id: body
            .terminal_id
            .map(|raw| {
                TerminalSessionId::new(raw).map_err(|e| PortError::Validation(e.to_string()))
            })
            .transpose()?,
        agent_profile_id: body.agent_profile_id,
        stage: body
            .stage
            .map(|raw| {
                CardJourneyStep::from_str_token(&raw)
                    .ok_or_else(|| PortError::Validation("invalid stage".into()))
            })
            .transpose()?,
        status,
        exit_code: body.exit_code,
        duration_ms: body.duration_ms,
        cost_usd: body.cost_usd,
        cost_usd_micros: body.cost_usd_micros,
        input_tokens: body.input_tokens,
        output_tokens: body.output_tokens,
        cache_read_tokens: body.cache_read_tokens,
        output_summary: body.output_summary,
        created_at_unix_ms: body.created_at_unix_ms,
    })
}
