use application::project::use_cases::remove_project::{RemoveProjectHandler, RemoveProjectQuery};
use bootstrap::Runtime;

use crate::texts::fail;

pub async fn run(runtime: &Runtime, id: String) {
    let handler = RemoveProjectHandler::new(runtime.projects());
    if let Err(err) = handler.handle(RemoveProjectQuery { project_id: id }).await {
        fail(err);
    }
}
