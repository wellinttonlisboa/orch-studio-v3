use axum::extract::{Path, Query, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use orch_application::knowledge::use_cases::{
    CreateAdrHandler, CreateAdrQuery, CreateMemoryHandler, CreateMemoryQuery, CreateRuleHandler,
    CreateRuleQuery, DeleteAdrHandler, DeleteAdrQuery, DeleteMemoryHandler, DeleteMemoryQuery,
    DeleteRuleHandler, DeleteRuleQuery, GetAdrHandler, GetAdrQuery, GetMemoryHandler,
    GetMemoryQuery, GetRuleHandler, GetRuleQuery, ListAdrsHandler, ListAdrsQuery,
    ListMemoriesHandler, ListMemoriesQuery, ListRulesHandler, ListRulesQuery, UpdateAdrHandler,
    UpdateAdrQuery, UpdateMemoryHandler, UpdateMemoryQuery, UpdateRuleHandler, UpdateRuleQuery,
};
use orch_contracts::knowledge::{AdrDto, MemoryDto, RuleDto};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/knowledge/adrs", get(list_adrs).post(create_adr))
        .route(
            "/api/projects/{id}/knowledge/adrs/{adr_id}",
            get(get_adr).put(update_adr).delete(delete_adr),
        )
        .route("/api/projects/{id}/knowledge/rules", get(list_rules).post(create_rule))
        .route(
            "/api/projects/{id}/knowledge/rules/{rule_id}",
            get(get_rule).put(update_rule).delete(delete_rule),
        )
        .route("/api/projects/{id}/knowledge/memories", get(list_memories).post(create_memory))
        .route(
            "/api/projects/{id}/knowledge/memories/{memory_id}",
            get(get_memory).put(update_memory).delete(delete_memory),
        )
}

#[derive(Deserialize)]
struct TagFilter {
    tag: Option<String>,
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

#[derive(Deserialize)]
struct MemoryBody {
    title: String,
    content: String,
    tags: Vec<String>,
    source: String,
    kind: String,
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

async fn get_adr(
    State(state): State<AppState>,
    Path((id, adr_id)): Path<(String, String)>,
) -> Result<Json<AdrDto>, ApiError> {
    let handler = GetAdrHandler::new(state.runtime.adrs());
    let out = handler.handle(GetAdrQuery { project_id: id, adr_id }).await?;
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

async fn get_rule(
    State(state): State<AppState>,
    Path((id, rule_id)): Path<(String, String)>,
) -> Result<Json<RuleDto>, ApiError> {
    let handler = GetRuleHandler::new(state.runtime.rules());
    let out = handler.handle(GetRuleQuery { project_id: id, rule_id }).await?;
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
    Query(filter): Query<TagFilter>,
) -> Result<Json<Vec<MemoryDto>>, ApiError> {
    let handler = ListMemoriesHandler::new(state.runtime.projects(), state.runtime.memories());
    let out = handler.handle(ListMemoriesQuery { project_id: id, tag: filter.tag }).await?;
    Ok(Json(out.items.into_iter().map(MemoryDto::from).collect()))
}

async fn create_memory(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<MemoryBody>,
) -> Result<Json<MemoryDto>, ApiError> {
    let handler = CreateMemoryHandler::new(
        state.runtime.projects(),
        state.runtime.memories(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(CreateMemoryQuery {
            project_id: id,
            title: body.title,
            content: body.content,
            tags: body.tags,
            source: body.source,
            kind: body.kind,
        })
        .await?;
    Ok(Json(MemoryDto::from(out.item)))
}

async fn get_memory(
    State(state): State<AppState>,
    Path((id, memory_id)): Path<(String, String)>,
) -> Result<Json<MemoryDto>, ApiError> {
    let handler = GetMemoryHandler::new(state.runtime.memories());
    let out = handler.handle(GetMemoryQuery { project_id: id, memory_id }).await?;
    Ok(Json(MemoryDto::from(out.item)))
}

async fn update_memory(
    State(state): State<AppState>,
    Path((id, memory_id)): Path<(String, String)>,
    Json(body): Json<MemoryBody>,
) -> Result<(), ApiError> {
    let handler = UpdateMemoryHandler::new(state.runtime.memories(), state.runtime.clock());
    handler
        .handle(UpdateMemoryQuery {
            project_id: id,
            memory_id,
            title: body.title,
            content: body.content,
            tags: body.tags,
            source: body.source,
            kind: body.kind,
        })
        .await?;
    Ok(())
}

async fn delete_memory(
    State(state): State<AppState>,
    Path((id, memory_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    let handler = DeleteMemoryHandler::new(state.runtime.memories());
    handler.handle(DeleteMemoryQuery { project_id: id, memory_id }).await?;
    Ok(())
}
