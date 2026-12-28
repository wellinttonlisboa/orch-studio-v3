//! Reads what is known about the projects, while the app is open: the documents that take long,
//! and the subjects of everything.

use std::sync::Arc;
use std::time::Duration;

use bootstrap::Runtime;
use domain::Project;
use tracing::warn;

/// How long until it looks for something new.
const LOOK_EVERY: Duration = Duration::from_secs(3);
/// Documents that take long, before it looks at the next project.
const DOCUMENTS_AT_ONCE: usize = 2;

/// Never ends. One project does not wait for all the parts of another.
pub async fn keep(runtime: Arc<Runtime>) {
    loop {
        let mut more = false;
        if !runtime.closing().is_near() {
            match runtime.projects().list().await {
                Ok(projects) => {
                    let waiting = runtime.waiting_documents().projects();
                    for project in projects.iter().filter(|own| !own.catalog().is_archived()) {
                        if waiting.contains(project.id()) {
                            more |= documents(&runtime, project).await;
                        }
                        more |=
                            runtime.subjects().go_on(project.id()).await.unwrap_or_else(|error| {
                                warn!(%error, "the subjects of a project were not read");
                                false
                            });
                    }
                }
                Err(error) => warn!(%error, "the projects were not read"),
            }
        }
        if !more {
            tokio::time::sleep(LOOK_EVERY).await;
        }
    }
}

async fn documents(runtime: &Runtime, project: &Project) -> bool {
    let read = runtime.knowledge_base().take_in(project, DOCUMENTS_AT_ONCE).await;
    read.unwrap_or_else(|error| {
        warn!(%error, "the documents of a project were not read");
        runtime.waiting_documents().forget(project.id());
        false
    })
}
