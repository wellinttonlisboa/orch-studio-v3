use orch_application::doctor::use_cases::run_doctor::{RunDoctorHandler, RunDoctorQuery};
use orch_bootstrap::OrchRuntime;
use orch_contracts::doctor::DoctorReportDto;

pub async fn run(runtime: &OrchRuntime, project: Option<String>, json: bool) {
    let handler = RunDoctorHandler::new(
        runtime.environment(),
        runtime.agents(),
        runtime.clock(),
        Some(runtime.projects()),
        runtime.workspace_inspector(),
        Some(runtime.git_workspace_inspector()),
        Some(runtime.orch_project_config_reader()),
    );
    match handler.handle(RunDoctorQuery { project_id: project }).await {
        Ok(out) => {
            let dto = DoctorReportDto::from(out);
            let body = if json {
                serde_json::to_string(&dto).unwrap_or_default()
            } else {
                serde_json::to_string_pretty(&dto).unwrap_or_default()
            };
            println!("{body}");
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}
