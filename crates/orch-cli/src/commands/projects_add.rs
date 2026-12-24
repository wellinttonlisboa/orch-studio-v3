use orch_application::project::use_cases::register_project::{
    RegisterProjectHandler, RegisterProjectQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::project::ProjectDto;

pub async fn run(runtime: &OrchRuntime, path: String, name: Option<String>, id: Option<String>) {
    let handler =
        RegisterProjectHandler::new(runtime.projects(), runtime.workspace(), runtime.clock());
    match handler.handle(RegisterProjectQuery { path, display_name: name, id_override: id }).await {
        Ok(out) => {
            let dto = ProjectDto::from(out.project);
            println!("{}", serde_json::to_string_pretty(&dto).unwrap_or_default());
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}
