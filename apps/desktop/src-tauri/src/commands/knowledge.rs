//! Knowledge Tauri IPC commands.
#![allow(missing_docs)]

use orch_application::knowledge::use_cases::{
    CreateAdrHandler, CreateAdrQuery, CreateMemoryHandler, CreateMemoryQuery, CreateRuleHandler,
    CreateRuleQuery, DeleteAdrHandler, DeleteAdrQuery, DeleteMemoryHandler, DeleteMemoryQuery,
    DeleteRuleHandler, DeleteRuleQuery, GetAdrHandler, GetAdrQuery, ListAdrsHandler, ListAdrsQuery,
    ListMemoriesHandler, ListMemoriesQuery, ListRulesHandler, ListRulesQuery, UpdateAdrHandler,
    UpdateAdrQuery, UpdateMemoryHandler, UpdateMemoryQuery, UpdateRuleHandler, UpdateRuleQuery,
};
use orch_contracts::knowledge::{
    AdrDto, MemoryDto, RuleDto, UpdateAdrInputDto, UpdateMemoryInputDto, UpdateRuleInputDto,
};

use super::{AppRuntime, CommandError};

#[tauri::command]
pub async fn list_adrs(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<Vec<AdrDto>, CommandError> {
    let handler = ListAdrsHandler::new(state.0.projects(), state.0.adrs());
    let out = handler.handle(ListAdrsQuery { project_id }).await.map_err(CommandError::port)?;
    Ok(out.items.into_iter().map(AdrDto::from).collect())
}

#[tauri::command]
pub async fn create_adr(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    title: String,
    context: String,
    decision: String,
    consequences: String,
) -> Result<AdrDto, CommandError> {
    let handler = CreateAdrHandler::new(state.0.projects(), state.0.adrs(), state.0.clock());
    let out = handler
        .handle(CreateAdrQuery { project_id, title, context, decision, consequences })
        .await
        .map_err(CommandError::port)?;
    Ok(AdrDto::from(out.item))
}

#[tauri::command]
pub async fn get_adr(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    adr_id: String,
) -> Result<AdrDto, CommandError> {
    let out = GetAdrHandler::new(state.0.adrs())
        .handle(GetAdrQuery { project_id, adr_id })
        .await
        .map_err(CommandError::port)?;
    Ok(AdrDto::from(out.item))
}

#[tauri::command]
pub async fn update_adr(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    adr_id: String,
    input: UpdateAdrInputDto,
) -> Result<(), CommandError> {
    UpdateAdrHandler::new(state.0.adrs(), state.0.clock())
        .handle(UpdateAdrQuery {
            project_id,
            adr_id,
            title: input.title,
            context: input.context,
            decision: input.decision,
            consequences: input.consequences,
            status: input.status,
        })
        .await
        .map_err(CommandError::port)
}

#[tauri::command]
pub async fn delete_adr(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    adr_id: String,
) -> Result<(), CommandError> {
    DeleteAdrHandler::new(state.0.adrs())
        .handle(DeleteAdrQuery { project_id, adr_id })
        .await
        .map_err(CommandError::port)
}

#[tauri::command]
pub async fn list_rules(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<Vec<RuleDto>, CommandError> {
    let handler = ListRulesHandler::new(state.0.projects(), state.0.rules());
    let out = handler.handle(ListRulesQuery { project_id }).await.map_err(CommandError::port)?;
    Ok(out.items.into_iter().map(RuleDto::from).collect())
}

#[tauri::command]
pub async fn create_rule(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    name: String,
    description: String,
    severity: String,
    scope: String,
    pattern: String,
) -> Result<RuleDto, CommandError> {
    let handler = CreateRuleHandler::new(state.0.projects(), state.0.rules(), state.0.clock());
    let out = handler
        .handle(CreateRuleQuery { project_id, name, description, severity, scope, pattern })
        .await
        .map_err(CommandError::port)?;
    Ok(RuleDto::from(out.item))
}

#[tauri::command]
pub async fn update_rule(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    rule_id: String,
    input: UpdateRuleInputDto,
) -> Result<(), CommandError> {
    UpdateRuleHandler::new(state.0.rules(), state.0.clock())
        .handle(UpdateRuleQuery {
            project_id,
            rule_id,
            name: input.name,
            description: input.description,
            severity: input.severity,
            scope: input.scope,
            pattern: input.pattern,
        })
        .await
        .map_err(CommandError::port)
}

#[tauri::command]
pub async fn delete_rule(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    rule_id: String,
) -> Result<(), CommandError> {
    DeleteRuleHandler::new(state.0.rules())
        .handle(DeleteRuleQuery { project_id, rule_id })
        .await
        .map_err(CommandError::port)
}

#[tauri::command]
pub async fn list_memories(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    tag: Option<String>,
) -> Result<Vec<MemoryDto>, CommandError> {
    let handler = ListMemoriesHandler::new(state.0.projects(), state.0.memories());
    let out =
        handler.handle(ListMemoriesQuery { project_id, tag }).await.map_err(CommandError::port)?;
    Ok(out.items.into_iter().map(MemoryDto::from).collect())
}

#[tauri::command]
pub async fn create_memory(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    title: String,
    content: String,
    tags: Vec<String>,
    source: String,
    kind: String,
) -> Result<MemoryDto, CommandError> {
    let handler = CreateMemoryHandler::new(state.0.projects(), state.0.memories(), state.0.clock());
    let out = handler
        .handle(CreateMemoryQuery { project_id, title, content, tags, source, kind })
        .await
        .map_err(CommandError::port)?;
    Ok(MemoryDto::from(out.item))
}

#[tauri::command]
pub async fn update_memory(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    memory_id: String,
    input: UpdateMemoryInputDto,
) -> Result<(), CommandError> {
    UpdateMemoryHandler::new(state.0.memories(), state.0.clock())
        .handle(UpdateMemoryQuery {
            project_id,
            memory_id,
            title: input.title,
            content: input.content,
            tags: input.tags,
            source: input.source,
            kind: input.kind,
        })
        .await
        .map_err(CommandError::port)
}

#[tauri::command]
pub async fn delete_memory(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    memory_id: String,
) -> Result<(), CommandError> {
    DeleteMemoryHandler::new(state.0.memories())
        .handle(DeleteMemoryQuery { project_id, memory_id })
        .await
        .map_err(CommandError::port)
}
