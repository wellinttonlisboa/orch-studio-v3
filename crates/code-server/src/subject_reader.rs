//! Reads the subjects of what is known about the projects, while the app is open.

use std::sync::Arc;
use std::time::Duration;

use bootstrap::Runtime;
use tracing::warn;

/// How long until it looks for something new.
const LOOK_EVERY: Duration = Duration::from_secs(3);

/// Never ends. One project does not wait for all the parts of another.
pub async fn keep(runtime: Arc<Runtime>) {
    loop {
        let mut more = false;
        if !runtime.closing().is_near() {
            match runtime.projects().list().await {
                Ok(projects) => {
                    for project in projects.iter().filter(|own| !own.catalog().is_archived()) {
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
