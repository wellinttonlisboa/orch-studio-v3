//! Global skills Tauri IPC commands.

use orch_application::skills::use_cases::{
    DeleteGlobalSkillHandler, DeleteGlobalSkillQuery, GetGlobalSkillHandler, GetGlobalSkillQuery,
    ListGlobalSkillsHandler, ListGlobalSkillsQuery, SaveGlobalSkillHandler, SaveGlobalSkillQuery,
};
use orch_contracts::skills::SkillDto;

use super::{AppRuntime, CommandError};

/// Lists global skills stored under `~/.orch-v3/skills/`.
#[tauri::command]
pub async fn list_global_skills(
    state: tauri::State<'_, AppRuntime>,
) -> Result<Vec<SkillDto>, CommandError> {
    let handler = ListGlobalSkillsHandler::new(state.0.global_skills());
    let out = handler.handle(ListGlobalSkillsQuery).await.map_err(CommandError::port)?;
    Ok(out.items.into_iter().map(SkillDto::from).collect())
}

/// Loads a single global skill by slug.
#[tauri::command]
pub async fn get_global_skill(
    state: tauri::State<'_, AppRuntime>,
    slug: String,
) -> Result<SkillDto, CommandError> {
    let handler = GetGlobalSkillHandler::new(state.0.global_skills());
    let out = handler.handle(GetGlobalSkillQuery { slug }).await.map_err(CommandError::port)?;
    Ok(SkillDto::from(out.item))
}

/// Creates or updates a global skill markdown file.
#[tauri::command]
pub async fn save_global_skill(
    state: tauri::State<'_, AppRuntime>,
    skill: SkillDto,
) -> Result<SkillDto, CommandError> {
    let handler = SaveGlobalSkillHandler::new(state.0.global_skills(), state.0.clock());
    let out = handler
        .handle(SaveGlobalSkillQuery {
            slug: skill.slug,
            name: skill.name,
            description: skill.description,
            body_markdown: skill.body_markdown,
            tags: skill.tags,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(SkillDto::from(out.item))
}

/// Deletes a global skill directory.
#[tauri::command]
pub async fn delete_global_skill(
    state: tauri::State<'_, AppRuntime>,
    slug: String,
) -> Result<(), CommandError> {
    let handler = DeleteGlobalSkillHandler::new(state.0.global_skills());
    handler.handle(DeleteGlobalSkillQuery { slug }).await.map_err(CommandError::port)
}
