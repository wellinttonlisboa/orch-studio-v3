use orch_application::project::use_cases::analyze_project::{
    AnalyzeProjectHandler, AnalyzeProjectQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::project::ProjectAnalysisDto;

use crate::texts::fail;

pub async fn run(runtime: &OrchRuntime, path: String, json: bool) {
    let handler = AnalyzeProjectHandler::new(
        runtime.workspace_inspector(),
        runtime.agents(),
        runtime.git_workspace_inspector(),
    );
    match handler.handle(AnalyzeProjectQuery { path }).await {
        Ok(out) => {
            let dto = ProjectAnalysisDto::from(out);
            print_json(&dto, json);
        }
        Err(err) => {
            fail(err);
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
