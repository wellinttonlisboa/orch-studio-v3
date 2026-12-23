use orch_application::sprints::use_cases::compute_sprint_report::{
    ComputeSprintReportHandler, ComputeSprintReportQuery,
};
use orch_application::sprints::use_cases::create_sprint::{CreateSprintHandler, CreateSprintQuery};
use orch_application::sprints::use_cases::get_sprint::{GetSprintHandler, GetSprintQuery};
use orch_application::sprints::use_cases::list_sprints::{ListSprintsHandler, ListSprintsQuery};
use orch_application::sprints::use_cases::update_sprint::{UpdateSprintHandler, UpdateSprintQuery};
use orch_bootstrap::OrchRuntime;
use orch_contracts::sprints::{SprintDto, SprintReportDto};

use super::sprint_cli::SprintCommands;

fn scope_from(global: bool, project_id: Option<String>) -> (String, Option<String>) {
    if global { ("global".into(), None) } else { ("project".into(), project_id) }
}

pub async fn run(rt: &OrchRuntime, command: SprintCommands) {
    match command {
        SprintCommands::List { project_id, global } => {
            let (scope_kind, pid) = scope_from(global, project_id);
            let handler = ListSprintsHandler::new(rt.sprints());
            match handler.handle(ListSprintsQuery { scope_kind, project_id: pid }).await {
                Ok(out) => {
                    let dtos: Vec<SprintDto> =
                        out.sprints.into_iter().map(SprintDto::from).collect();
                    println!("{}", serde_json::to_string_pretty(&dtos).unwrap_or_default());
                }
                Err(err) => eprintln!("{err}"),
            }
        }
        SprintCommands::Create { project_id, global, name, goal, start, end } => {
            let (scope_kind, pid) = scope_from(global, project_id);
            let handler = CreateSprintHandler::new(rt.projects(), rt.sprints(), rt.clock());
            match handler
                .handle(CreateSprintQuery {
                    scope_kind,
                    project_id: pid,
                    name,
                    goal,
                    start_date_unix_ms: start,
                    end_date_unix_ms: end,
                })
                .await
            {
                Ok(out) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&SprintDto::from(out.sprint))
                            .unwrap_or_default()
                    );
                }
                Err(err) => eprintln!("{err}"),
            }
        }
        SprintCommands::Show { sprint_id, project_id, global } => {
            let (scope_kind, pid) = scope_from(global, project_id);
            let handler = GetSprintHandler::new(rt.sprints());
            match handler.handle(GetSprintQuery { scope_kind, project_id: pid, sprint_id }).await {
                Ok(out) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&SprintDto::from(out.sprint))
                            .unwrap_or_default()
                    );
                }
                Err(err) => eprintln!("{err}"),
            }
        }
        SprintCommands::Update {
            sprint_id,
            project_id,
            global,
            name,
            goal,
            start,
            end,
            status,
        } => {
            let (scope_kind, pid) = scope_from(global, project_id);
            let get = GetSprintHandler::new(rt.sprints());
            let existing = match get
                .handle(GetSprintQuery {
                    scope_kind: scope_kind.clone(),
                    project_id: pid.clone(),
                    sprint_id: sprint_id.clone(),
                })
                .await
            {
                Ok(o) => o.sprint,
                Err(err) => {
                    eprintln!("{err}");
                    return;
                }
            };
            let handler = UpdateSprintHandler::new(rt.sprints(), rt.clock());
            match handler
                .handle(UpdateSprintQuery {
                    scope_kind,
                    project_id: pid,
                    sprint_id,
                    name: name.unwrap_or_else(|| existing.name().to_owned()),
                    goal: goal.unwrap_or_else(|| existing.goal().to_owned()),
                    start_date_unix_ms: start.unwrap_or(existing.start_date_unix_ms()),
                    end_date_unix_ms: end.or(existing.end_date_unix_ms()),
                    status,
                })
                .await
            {
                Ok(()) => println!("ok"),
                Err(err) => eprintln!("{err}"),
            }
        }
        SprintCommands::Report { sprint_id, project_id, global } => {
            let (scope_kind, pid) = scope_from(global, project_id);
            let handler = ComputeSprintReportHandler::new(rt.boards(), rt.sprints());
            match handler
                .handle(ComputeSprintReportQuery { scope_kind, project_id: pid, sprint_id })
                .await
            {
                Ok(out) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&SprintReportDto::from(out.report))
                            .unwrap_or_default()
                    );
                }
                Err(err) => eprintln!("{err}"),
            }
        }
    }
}
