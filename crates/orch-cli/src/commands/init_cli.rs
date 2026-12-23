use orch_application::project::use_cases::analyze_project::{
    AnalyzeProjectHandler, AnalyzeProjectQuery,
};
use orch_application::project::use_cases::initialize_project::{
    InitializeProjectHandler, InitializeProjectQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::project::{ProjectAnalysisDto, ProjectInitResultDto};

pub async fn run_analyze(runtime: &OrchRuntime, path: String, json: bool) {
    let handler = AnalyzeProjectHandler::new(runtime.workspace_inspector(), runtime.agents());
    match handler.handle(AnalyzeProjectQuery { path }).await {
        Ok(out) => {
            let dto = ProjectAnalysisDto::from(out);
            print_json(&dto, json);
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}

pub async fn run_init(
    runtime: &OrchRuntime,
    path: String,
    name: Option<String>,
    init_git: bool,
    json: bool,
) {
    let handler = InitializeProjectHandler::new(
        runtime.projects(),
        runtime.workspace(),
        runtime.project_initializer(),
    );
    match handler.handle(InitializeProjectQuery { path, display_name: name, init_git }).await {
        Ok(out) => {
            let dto = ProjectInitResultDto::from(out);
            print_json(&dto, json);
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}

fn print_json<T: serde::Serialize>(value: &T, compact: bool) {
    let body = if compact {
        serde_json::to_string(value).unwrap_or_default()
    } else {
        serde_json::to_string_pretty(value).unwrap_or_default()
    };
    println!("{body}");
}
