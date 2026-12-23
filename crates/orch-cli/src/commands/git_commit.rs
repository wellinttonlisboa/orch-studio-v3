use orch_application::git::use_cases::commit_changes::{CommitChangesHandler, CommitChangesQuery};
use orch_bootstrap::OrchRuntime;

pub async fn run(runtime: &OrchRuntime, project_id: String, message: String) {
    let handler = CommitChangesHandler::new(runtime.projects(), runtime.git());
    if let Err(err) = handler.handle(CommitChangesQuery { project_id, message }).await {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
