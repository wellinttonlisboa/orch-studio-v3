use application::board::use_cases::create_card::CreateCardHandler;
use application::issue::use_cases::{
    CreateCardFromIssueCommand, CreateCardFromIssueHandler, DecideIssueChangeCommand,
    DecideIssueChangeHandler, GetCardIssueHandler, GetCardIssueQuery, GetIssueSourceHandler,
    GetTrackerAccountHandler, ListIssueFiltersHandler, ReadIssueHandler, ReadIssueQuery,
    SaveIssueKeyCommand, SaveIssueKeyHandler, SaveIssueSourceCommand, SaveIssueSourceHandler,
    SearchIssuesHandler, SearchIssuesQuery,
};
use application::shared::ports::PortError;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use contracts::board::CardDto;
use contracts::issue::{
    CardIssueDto, CreateCardFromIssueBody, DecideIssueChangeBody, IssueDto, IssueFiltersDto,
    IssuePageDto, IssueSourceDto, SaveIssueKeyBody, SaveIssueSourceBody, TrackerAccountDto,
};
use domain::{IssuePerson, IssueSearch, IssueStateChoice, TrackedProject};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::routes::board::ensure_worktree_spec;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/issue-source", get(source).put(save_source))
        .route("/api/projects/{id}/issue-source/key", put(save_key))
        .route("/api/projects/{id}/issue-source/account", get(account))
        .route("/api/projects/{id}/issue-filters", get(filters))
        .route("/api/projects/{id}/issues", get(search))
        .route("/api/projects/{id}/issues/{number}", get(read))
        .route("/api/projects/{id}/issues/{number}/card", post(create_card))
        .route("/api/projects/{id}/cards/{card_id}/issue", get(card_issue).post(decide))
}

async fn source(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Option<IssueSourceDto>>, ApiError> {
    let runtime = &state.runtime;
    let handler = GetIssueSourceHandler::new(runtime.issue_sources(), runtime.tracker_keys());
    Ok(Json(handler.handle(&id).await?.map(Into::into)))
}

async fn save_source(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<SaveIssueSourceBody>,
) -> Result<Json<Option<IssueSourceDto>>, ApiError> {
    let types = body.card_types.into_iter();
    SaveIssueSourceHandler::new(state.runtime.issue_sources())
        .handle(SaveIssueSourceCommand {
            project_id: id.clone(),
            address: body.address,
            project: body
                .project
                .map(|own| TrackedProject { id: u64::from(own.id), name: own.name }),
            card_types: types.map(|own| (own.kind, own.card_type)).collect(),
        })
        .await?;
    source(State(state), Path(id)).await
}

async fn save_key(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<SaveIssueKeyBody>,
) -> Result<Json<TrackerAccountDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = SaveIssueKeyHandler::new(
        runtime.issue_sources(),
        runtime.issue_tracker(),
        runtime.secret_store(),
        runtime.secret_metadata(),
        runtime.clock(),
    );
    let command = SaveIssueKeyCommand { project_id: id, address: body.address, key: body.key };
    Ok(Json(handler.handle(command).await?.into()))
}

async fn account(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<TrackerAccountDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = GetTrackerAccountHandler::new(runtime.tracker_keys(), runtime.issue_tracker());
    Ok(Json(handler.handle(&id).await?.into()))
}

async fn filters(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<IssueFiltersDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = ListIssueFiltersHandler::new(runtime.tracker_keys(), runtime.issue_tracker());
    Ok(Json(handler.handle(&id).await?.into()))
}

/// Blank values are the same as missing ones.
#[derive(Debug, Default, Deserialize)]
struct SearchParams {
    #[serde(default)]
    text: String,
    state: Option<String>,
    person: Option<String>,
    kind: Option<u64>,
    version: Option<u64>,
    #[serde(default)]
    page: u32,
}

fn token<T>(raw: Option<&String>, read: fn(&str) -> Option<T>) -> Result<Option<T>, PortError> {
    let own = raw.filter(|own| !own.is_empty());
    own.map(|own| read(own).ok_or_else(|| PortError::invalid("request.invalid_value", own)))
        .transpose()
}

async fn search(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<SearchParams>,
) -> Result<Json<IssuePageDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = SearchIssuesHandler::new(
        runtime.tracker_keys(),
        runtime.issue_tracker(),
        runtime.boards(),
        runtime.card_issues(),
    );
    let search = IssueSearch {
        state: token(params.state.as_ref(), IssueStateChoice::parse)?.unwrap_or_default(),
        person: token(params.person.as_ref(), IssuePerson::parse)?,
        text: params.text,
        kind: params.kind,
        version: params.version,
        page: params.page,
    };
    Ok(Json(handler.handle(SearchIssuesQuery { project_id: id, search }).await?.into()))
}

async fn read(
    State(state): State<AppState>,
    Path((project_id, number)): Path<(String, u64)>,
) -> Result<Json<IssueDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = ReadIssueHandler::new(
        runtime.tracker_keys(),
        runtime.issue_tracker(),
        runtime.boards(),
        runtime.card_issues(),
    );
    Ok(Json(handler.handle(ReadIssueQuery { project_id, number }).await?.into()))
}

async fn create_card(
    State(state): State<AppState>,
    Path((project_id, number)): Path<(String, u64)>,
    Json(body): Json<CreateCardFromIssueBody>,
) -> Result<Json<CardDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = CreateCardFromIssueHandler::new(
        runtime.tracker_keys(),
        runtime.issue_tracker(),
        runtime.boards(),
        runtime.card_issues(),
        CreateCardHandler::new(
            runtime.projects(),
            runtime.boards(),
            runtime.card_spec_scaffolder(),
            runtime.clock(),
        ),
    );
    let command = CreateCardFromIssueCommand {
        project_id: project_id.clone(),
        number,
        owner_handle: body.owner_handle,
    };
    let card = handler.handle(command).await?;
    ensure_worktree_spec(&state, project_id, &card, (None, None)).await?;
    Ok(Json(CardDto::from(card)))
}

async fn card_issue(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<Option<CardIssueDto>>, ApiError> {
    let runtime = &state.runtime;
    let handler = GetCardIssueHandler::new(
        runtime.tracker_keys(),
        runtime.issue_tracker(),
        runtime.boards(),
        runtime.card_issues(),
    );
    let own = handler.handle(GetCardIssueQuery { project_id, card_id }).await?;
    Ok(Json(own.map(Into::into)))
}

async fn decide(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<DecideIssueChangeBody>,
) -> Result<StatusCode, ApiError> {
    let runtime = &state.runtime;
    DecideIssueChangeHandler::new(
        runtime.tracker_keys(),
        runtime.issue_tracker(),
        runtime.boards(),
        runtime.card_issues(),
    )
    .handle(DecideIssueChangeCommand { project_id, card_id, take: body.take })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
