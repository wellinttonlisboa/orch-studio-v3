use application::project::use_cases::list_projects::{ListProjectsHandler, ListProjectsQuery};
use bootstrap::Runtime;
use contracts::project::ProjectDto;

use crate::texts::fail;

pub async fn run(runtime: &Runtime) {
    let handler = ListProjectsHandler::new(runtime.projects());
    match handler.handle(ListProjectsQuery).await {
        Ok(out) => {
            let dtos: Vec<ProjectDto> = out.projects.into_iter().map(Into::into).collect();
            println!("{}", serde_json::to_string_pretty(&dtos).unwrap_or_default());
        }
        Err(err) => {
            fail(err);
        }
    }
}
