use orch_application::project::use_cases::remove_project::{
    RemoveProjectHandler, RemoveProjectQuery,
};
use orch_bootstrap::OrchRuntime;

pub async fn run(runtime: &OrchRuntime, id: String) {
    let handler = RemoveProjectHandler::new(runtime.projects());
    if let Err(err) = handler.handle(RemoveProjectQuery { project_id: id }).await {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
