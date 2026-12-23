use orch_application::git::use_cases::get_project_git_status::{
    GetProjectGitStatusHandler, GetProjectGitStatusQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::git::GitStatusDto;

pub async fn run(runtime: &OrchRuntime, project_id: String) {
    let handler = GetProjectGitStatusHandler::new(runtime.projects(), runtime.git());
    match handler.handle(GetProjectGitStatusQuery { project_id }).await {
        Ok(out) => {
            let dto = GitStatusDto::from(out.status);
            println!("{}", serde_json::to_string_pretty(&dto).unwrap_or_default());
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}
