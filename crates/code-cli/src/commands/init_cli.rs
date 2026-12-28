use application::project::use_cases::initialize_project::{
    InitializeProjectHandler, InitializeProjectQuery,
};
use bootstrap::Runtime;
use contracts::project::ProjectInitResultDto;

use crate::texts::fail;

pub async fn run(
    runtime: &Runtime,
    path: String,
    name: Option<String>,
    init_git: bool,
    json: bool,
) {
    let handler = InitializeProjectHandler::new(
        runtime.projects(),
        runtime.workspace(),
        runtime.project_initializer(),
        runtime.new_project_defaults(),
        runtime.clock(),
    );
    match handler
        .handle(InitializeProjectQuery { path, display_name: name, init_git: Some(init_git) })
        .await
    {
        Ok(out) => {
            let dto = ProjectInitResultDto::from(out);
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
