//! `cs skills` handlers.

use std::path::Path;

use application::shared::ports::PortError;
use application::skills::use_cases::{
    DeleteSkillHandler, DeleteSkillQuery, GetSkillHandler, GetSkillQuery, ListSkillsHandler,
    ListSkillsQuery, SaveSkillHandler, SaveSkillQuery,
};
use bootstrap::Runtime;
use contracts::skills::SkillDto;

use crate::texts::{fail, tell, text};

/// Payload for `cs skills save`.
pub struct SkillsSaveArgs {
    /// Registered project id.
    pub project: String,
    /// Skill slug.
    pub slug: String,
    /// Display name.
    pub name: String,
    /// Description.
    pub description: String,
    /// Optional markdown body file path.
    pub body_file: Option<String>,
    /// Inline markdown body when no file is provided.
    pub body: String,
    /// Tags.
    pub tags: Vec<String>,
    /// Emit JSON output.
    pub json: bool,
}

pub async fn run_list(rt: &Runtime, project: String, json: bool) {
    let handler = ListSkillsHandler::new(rt.projects(), rt.skills(), rt.global_skills());
    match handler.handle(ListSkillsQuery { project_id: project }).await {
        Ok(out) => {
            // Apart from the list, which programs read.
            for own in &out.unreadable {
                tell(PortError::rejected(format!("{}: {}", own.problem, own.place)));
            }
            let dtos: Vec<SkillDto> = out.skills.into_iter().map(SkillDto::from).collect();
            if json {
                println!("{}", serde_json::to_string_pretty(&dtos).unwrap_or_default());
            } else {
                for dto in dtos {
                    println!("{} — {}", dto.slug, dto.name);
                }
            }
        }
        Err(err) => {
            fail(err);
        }
    }
}

pub async fn run_show(rt: &Runtime, project: String, slug: String, json: bool) {
    let handler = GetSkillHandler::new(rt.projects(), rt.skills(), rt.global_skills());
    match handler.handle(GetSkillQuery { project_id: project, slug }).await {
        Ok(out) => {
            let dto = SkillDto::from(out.item);
            if json {
                println!("{}", serde_json::to_string_pretty(&dto).unwrap_or_default());
            } else {
                println!("{}\n\n{}", dto.name, dto.body_markdown);
            }
        }
        Err(err) => {
            fail(err);
        }
    }
}

pub async fn run_save(rt: &Runtime, args: SkillsSaveArgs) {
    let body_markdown = args.body_file.as_deref().map_or(args.body, |path| {
        std::fs::read_to_string(Path::new(path))
            .unwrap_or_else(|err| fail(PortError::Io(format!("{path}: {err}"))))
    });
    let handler = SaveSkillHandler::new(rt.projects(), rt.skill_reader(), rt.clock());
    match handler
        .handle(SaveSkillQuery {
            project_id: args.project,
            slug: args.slug,
            name: args.name,
            description: args.description,
            body_markdown,
            tags: args.tags,
        })
        .await
    {
        Ok(out) => {
            let dto = SkillDto::from(out.item);
            if args.json {
                println!("{}", serde_json::to_string_pretty(&dto).unwrap_or_default());
            } else {
                println!("{}", text("skills.saved", &dto.slug));
            }
        }
        Err(err) => {
            fail(err);
        }
    }
}

pub async fn run_delete(rt: &Runtime, project: String, slug: String) {
    let handler = DeleteSkillHandler::new(rt.skills());
    if let Err(err) = handler.handle(DeleteSkillQuery { project_id: project, slug }).await {
        fail(err);
    }
    println!("{}", text("skills.deleted", ""));
}
