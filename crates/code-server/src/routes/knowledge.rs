use application::knowledge::use_cases::{
    CorrectProposalHandler, CreateAdrHandler, CreateAdrQuery, CreateRuleHandler, CreateRuleQuery,
    DeleteAdrHandler, DeleteAdrQuery, DeleteMemoryHandler, DeleteRuleHandler, DeleteRuleQuery,
    DiscardProposalHandler, ForgetUnansweredSearchHandler, GetDocumentSourcesHandler,
    GetMemoryChoicesHandler, GetSubjectReadingHandler, KeepProposalHandler, ListAdrsHandler,
    ListAdrsQuery, ListMemoriesHandler, ListProposalsHandler, ListRulesHandler, ListRulesQuery,
    ListUnansweredSearchesHandler, SaveDocumentSourcesHandler, SaveMemoryChoicesHandler,
    SaveMemoryHandler, SaveMemoryQuery, SearchKnowledgeHandler, SearchKnowledgeQuery,
    UpdateAdrHandler, UpdateAdrQuery, UpdateRuleHandler, UpdateRuleQuery,
};
use application::shared::ports::PortError;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use contracts::knowledge::{
    AdrDto, DocumentSourcesDto, DocumentSourcesInputDto, ForgetUnansweredSearchDto,
    FoundKnowledgeDto, MemoryChoicesDto, MemoryDto, MemoryInputDto, MemoryProposalDto,
    MemoryProposalInputDto, MemorySettingsDto, RuleDto, SubjectReadingDto, UnansweredSearchDto,
};
use domain::{AgentKindSlug, LearnMode, MemoryChoices, SubjectReader};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/knowledge/adrs", get(list_adrs).post(create_adr))
        .route("/api/projects/{id}/knowledge/adrs/{adr_id}", put(update_adr).delete(delete_adr))
        .route("/api/projects/{id}/knowledge/rules", get(list_rules).post(create_rule))
        .route("/api/projects/{id}/knowledge/rules/{rule_id}", put(update_rule).delete(delete_rule))
        .route("/api/projects/{id}/knowledge/memories", get(list_memories).post(create_memory))
        .route(
            "/api/projects/{id}/knowledge/memories/{memory_id}",
            put(update_memory).delete(delete_memory),
        )
        .route("/api/projects/{id}/knowledge/proposals", get(list_proposals))
        .route(
            "/api/projects/{id}/knowledge/proposals/{memory_id}",
            put(correct_proposal).delete(discard_proposal),
        )
        .route("/api/projects/{id}/knowledge/proposals/{memory_id}/keep", post(keep_proposal))
        .route("/api/projects/{id}/knowledge/documents", get(get_documents).put(save_documents))
        .route("/api/projects/{id}/knowledge/search", get(search))
        .route("/api/projects/{id}/knowledge/unanswered", get(list_unanswered))
        .route("/api/projects/{id}/knowledge/unanswered/forget", post(forget_unanswered))
        .route("/api/subject-reading", get(get_subject_reading))
        .route("/api/subject-reading/model", post(fetch_model).delete(remove_model))
        .route("/api/subject-reading/retry", post(read_again))
        .route("/api/memory-choices", get(get_choices).put(save_choices))
}

#[derive(Deserialize)]
struct AdrBody {
    title: String,
    context: String,
    decision: String,
    consequences: String,
}

#[derive(Deserialize)]
struct UpdateAdrBody {
    title: String,
    context: String,
    decision: String,
    consequences: String,
    status: Option<String>,
}

#[derive(Deserialize)]
struct RuleBody {
    name: String,
    description: String,
    severity: String,
    scope: String,
    pattern: String,
}

async fn list_adrs(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<AdrDto>>, ApiError> {
    let handler = ListAdrsHandler::new(state.runtime.projects(), state.runtime.adrs());
    let out = handler.handle(ListAdrsQuery { project_id: id }).await?;
    Ok(Json(out.items.into_iter().map(AdrDto::from).collect()))
}

async fn create_adr(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<AdrBody>,
) -> Result<Json<AdrDto>, ApiError> {
    let handler = CreateAdrHandler::new(
        state.runtime.projects(),
        state.runtime.adrs(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(CreateAdrQuery {
            project_id: id,
            title: body.title,
            context: body.context,
            decision: body.decision,
            consequences: body.consequences,
        })
        .await?;
    Ok(Json(AdrDto::from(out.item)))
}

async fn update_adr(
    State(state): State<AppState>,
    Path((id, adr_id)): Path<(String, String)>,
    Json(body): Json<UpdateAdrBody>,
) -> Result<(), ApiError> {
    let handler = UpdateAdrHandler::new(state.runtime.adrs(), state.runtime.clock());
    handler
        .handle(UpdateAdrQuery {
            project_id: id,
            adr_id,
            title: body.title,
            context: body.context,
            decision: body.decision,
            consequences: body.consequences,
            status: body.status,
        })
        .await?;
    Ok(())
}

async fn delete_adr(
    State(state): State<AppState>,
    Path((id, adr_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    let handler = DeleteAdrHandler::new(state.runtime.adrs());
    handler.handle(DeleteAdrQuery { project_id: id, adr_id }).await?;
    Ok(())
}

async fn list_rules(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<RuleDto>>, ApiError> {
    let handler = ListRulesHandler::new(state.runtime.projects(), state.runtime.rules());
    let out = handler.handle(ListRulesQuery { project_id: id }).await?;
    Ok(Json(out.items.into_iter().map(RuleDto::from).collect()))
}

async fn create_rule(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<RuleBody>,
) -> Result<Json<RuleDto>, ApiError> {
    let handler = CreateRuleHandler::new(
        state.runtime.projects(),
        state.runtime.rules(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(CreateRuleQuery {
            project_id: id,
            name: body.name,
            description: body.description,
            severity: body.severity,
            scope: body.scope,
            pattern: body.pattern,
        })
        .await?;
    Ok(Json(RuleDto::from(out.item)))
}

async fn update_rule(
    State(state): State<AppState>,
    Path((id, rule_id)): Path<(String, String)>,
    Json(body): Json<RuleBody>,
) -> Result<(), ApiError> {
    let handler = UpdateRuleHandler::new(state.runtime.rules(), state.runtime.clock());
    handler
        .handle(UpdateRuleQuery {
            project_id: id,
            rule_id,
            name: body.name,
            description: body.description,
            severity: body.severity,
            scope: body.scope,
            pattern: body.pattern,
        })
        .await?;
    Ok(())
}

async fn delete_rule(
    State(state): State<AppState>,
    Path((id, rule_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    let handler = DeleteRuleHandler::new(state.runtime.rules());
    handler.handle(DeleteRuleQuery { project_id: id, rule_id }).await?;
    Ok(())
}

async fn list_memories(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<MemoryDto>>, ApiError> {
    let handler = ListMemoriesHandler::new(
        state.runtime.memories(),
        state.runtime.memory_uses(),
        state.runtime.boards(),
        state.runtime.agent_sessions(),
    );
    Ok(Json(handler.handle(id).await?.into_iter().map(MemoryDto::from).collect()))
}

async fn save_memory(
    state: &AppState,
    project_id: String,
    id: Option<String>,
    body: MemoryInputDto,
) -> Result<domain::Memory, ApiError> {
    let handler = SaveMemoryHandler::new(state.runtime.memories(), state.runtime.clock());
    let MemoryInputDto { owner, kind, text } = body;
    Ok(handler.handle(SaveMemoryQuery { project_id, id, owner, kind, text }).await?)
}

async fn create_memory(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<MemoryInputDto>,
) -> Result<Json<MemoryDto>, ApiError> {
    Ok(Json(save_memory(&state, id, None, body).await?.into()))
}

async fn update_memory(
    State(state): State<AppState>,
    Path((id, memory_id)): Path<(String, String)>,
    Json(body): Json<MemoryInputDto>,
) -> Result<(), ApiError> {
    save_memory(&state, id, Some(memory_id), body).await?;
    Ok(())
}

async fn delete_memory(
    State(state): State<AppState>,
    Path((id, memory_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    let handler = DeleteMemoryHandler::new(state.runtime.memories(), state.runtime.memory_uses());
    Ok(handler.handle(id, memory_id).await?)
}

async fn list_proposals(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<MemoryProposalDto>>, ApiError> {
    let handler = ListProposalsHandler {
        proposals: state.runtime.memory_proposals(),
        memories: state.runtime.memories(),
        boards: state.runtime.boards(),
        sessions: state.runtime.agent_sessions(),
    };
    Ok(Json(handler.handle(id).await?.into_iter().map(Into::into).collect()))
}

async fn correct_proposal(
    State(state): State<AppState>,
    Path((id, memory_id)): Path<(String, String)>,
    Json(body): Json<MemoryProposalInputDto>,
) -> Result<(), ApiError> {
    let handler = CorrectProposalHandler { proposals: state.runtime.memory_proposals() };
    Ok(handler.handle(id, memory_id, &body.kind, &body.text).await?)
}

async fn keep_proposal(
    State(state): State<AppState>,
    Path((id, memory_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    let handler = KeepProposalHandler {
        proposals: state.runtime.memory_proposals(),
        memories: state.runtime.memories(),
        clock: state.runtime.clock(),
    };
    Ok(handler.handle(id, memory_id).await?)
}

async fn discard_proposal(
    State(state): State<AppState>,
    Path((id, memory_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    let handler = DiscardProposalHandler { proposals: state.runtime.memory_proposals() };
    Ok(handler.handle(id, memory_id).await?)
}

/// More than a person reads.
const MOST_FOUND: usize = 50;

#[derive(Deserialize)]
struct SearchQuery {
    text: String,
}

async fn search(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Query(SearchQuery { text }): Query<SearchQuery>,
) -> Result<Json<Vec<FoundKnowledgeDto>>, ApiError> {
    let handler =
        SearchKnowledgeHandler::new(state.runtime.projects(), state.runtime.knowledge_base());
    let query = SearchKnowledgeQuery { project_id, text, most: MOST_FOUND };
    Ok(Json(handler.handle(query).await?.into_iter().map(Into::into).collect()))
}

async fn list_unanswered(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<UnansweredSearchDto>>, ApiError> {
    let handler = ListUnansweredSearchesHandler {
        unanswered: state.runtime.unanswered_searches(),
        boards: state.runtime.boards(),
        sessions: state.runtime.agent_sessions(),
    };
    Ok(Json(handler.handle(id).await?.into_iter().map(Into::into).collect()))
}

async fn forget_unanswered(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<ForgetUnansweredSearchDto>,
) -> Result<(), ApiError> {
    let unanswered = state.runtime.unanswered_searches();
    Ok(ForgetUnansweredSearchHandler { unanswered }.handle(id, &body.text).await?)
}

async fn get_documents(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<DocumentSourcesDto>, ApiError> {
    let handler =
        GetDocumentSourcesHandler::new(state.runtime.projects(), state.runtime.knowledge_base());
    Ok(Json(handler.handle(id).await?.into()))
}

async fn save_documents(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<DocumentSourcesInputDto>,
) -> Result<Json<DocumentSourcesDto>, ApiError> {
    let handler = SaveDocumentSourcesHandler::new(state.runtime.document_sources());
    handler.handle(id.clone(), body.paths).await?;
    get_documents(State(state), Path(id)).await
}

/// Without a project, the general level.
#[derive(Deserialize)]
struct LevelQuery {
    project_id: Option<String>,
}

async fn get_choices(
    State(state): State<AppState>,
    Query(level): Query<LevelQuery>,
) -> Result<Json<MemorySettingsDto>, ApiError> {
    let handler = GetMemoryChoicesHandler::new(state.runtime.memory_choices());
    Ok(Json(handler.handle(level.project_id).await?.into()))
}

async fn save_choices(
    State(state): State<AppState>,
    Query(level): Query<LevelQuery>,
    Json(body): Json<MemoryChoicesDto>,
) -> Result<Json<MemorySettingsDto>, ApiError> {
    let learn = body.learn.as_deref().map(LearnMode::parse).transpose();
    let learn = learn.map_err(PortError::rejected)?;
    let subjects = body.subjects.as_deref().map(SubjectReader::parse).transpose();
    let subjects = subjects.map_err(PortError::rejected)?;
    let subjects_cli = body.subjects_cli.map(AgentKindSlug::new).transpose();
    let subjects_cli = subjects_cli.map_err(PortError::rejected)?;
    let choices = MemoryChoices { remember: body.remember, learn, subjects, subjects_cli };
    let handler = SaveMemoryChoicesHandler::new(state.runtime.memory_choices());
    handler.handle(level.project_id.clone(), choices).await?;
    state.runtime.subjects().troubles.clear();
    get_choices(State(state), Query(level)).await
}

async fn get_subject_reading(
    State(state): State<AppState>,
    Query(level): Query<LevelQuery>,
) -> Result<Json<SubjectReadingDto>, ApiError> {
    let handler = GetSubjectReadingHandler {
        projects: state.runtime.projects(),
        base: state.runtime.knowledge_base(),
    };
    Ok(Json(handler.handle(level.project_id).await?.into()))
}

async fn fetch_model(State(state): State<AppState>) {
    state.runtime.subjects().local.fetch();
}

async fn remove_model(State(state): State<AppState>) -> Result<(), ApiError> {
    Ok(state.runtime.subjects().local.remove()?)
}

/// After a person changed a key, or got the network back.
async fn read_again(State(state): State<AppState>) {
    state.runtime.subjects().troubles.clear();
}
