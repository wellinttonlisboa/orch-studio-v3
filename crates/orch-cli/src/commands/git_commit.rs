use orch_application::git::use_cases::commit_changes::{CommitChangesHandler, CommitChangesQuery};
use orch_bootstrap::OrchRuntime;

use crate::texts::fail;

pub async fn run(runtime: &OrchRuntime, project_id: String, message: String) {
    let handler = CommitChangesHandler::new(runtime.projects(), runtime.git());
    if let Err(err) = handler.handle(CommitChangesQuery { project_id, message }).await {
        fail(err);
    }
}
