use orch_application::project::use_cases::list_projects::{ListProjectsHandler, ListProjectsQuery};
use orch_bootstrap::OrchRuntime;
use orch_contracts::project::ProjectDto;

pub async fn run(runtime: &OrchRuntime) {
    let handler = ListProjectsHandler::new(runtime.projects());
    match handler.handle(ListProjectsQuery).await {
        Ok(out) => {
            let dtos: Vec<ProjectDto> = out.projects.into_iter().map(Into::into).collect();
            println!("{}", serde_json::to_string_pretty(&dtos).unwrap_or_default());
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}
