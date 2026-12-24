//! Skills Tauri IPC commands.

use orch_application::skills::use_cases::{
    DeleteSkillHandler, DeleteSkillQuery, GetSkillHandler, GetSkillQuery, ListSkillsHandler,
    ListSkillsQuery, SaveSkillHandler, SaveSkillQuery,
};
use orch_contracts::skills::SkillDto;

use super::{AppRuntime, CommandError};

/// Lists project skills stored under `.orch-v3/skills/`.
#[tauri::command]
pub async fn list_skills(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<Vec<SkillDto>, CommandError> {
    let handler =
        ListSkillsHandler::new(state.0.projects(), state.0.skills(), state.0.global_skills());
    let out = handler.handle(ListSkillsQuery { project_id }).await.map_err(CommandError::port)?;
    Ok(out.items.into_iter().map(SkillDto::from).collect())
}

/// Loads a single project skill by slug.
#[tauri::command]
pub async fn get_skill(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    slug: String,
) -> Result<SkillDto, CommandError> {
    let handler =
        GetSkillHandler::new(state.0.projects(), state.0.skills(), state.0.global_skills());
    let out =
        handler.handle(GetSkillQuery { project_id, slug }).await.map_err(CommandError::port)?;
    Ok(SkillDto::from(out.item))
}

/// Creates or updates a project skill markdown file.
#[tauri::command]
pub async fn save_skill(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    skill: SkillDto,
) -> Result<SkillDto, CommandError> {
    let handler = SaveSkillHandler::new(state.0.projects(), state.0.skills(), state.0.clock());
    let out = handler
        .handle(SaveSkillQuery {
            project_id,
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

/// Deletes a project skill directory.
#[tauri::command]
pub async fn delete_skill(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    slug: String,
) -> Result<(), CommandError> {
    let handler = DeleteSkillHandler::new(state.0.skills());
    handler.handle(DeleteSkillQuery { project_id, slug }).await.map_err(CommandError::port)
}
