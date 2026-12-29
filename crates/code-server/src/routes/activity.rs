//! Agents at work, told as they change.

use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use application::agent_run::use_cases::ListWorkingAgentsHandler;
use axum::Router;
use axum::extract::State;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::get;
use bootstrap::Runtime;
use contracts::agent_run::WorkingAgentDto;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;

use crate::state::AppState;

const LOOK_EVERY: Duration = Duration::from_secs(2);

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/events/activity", get(sse_activity))
}

async fn sse_activity(
    State(state): State<AppState>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let (tx, rx) = mpsc::channel::<Result<Event, Infallible>>(4);
    let runtime: Arc<Runtime> = Arc::clone(&state.runtime);
    tokio::spawn(async move {
        let mut last = String::new();
        loop {
            let handler = ListWorkingAgentsHandler::new(
                runtime.projects(),
                runtime.agent_run_registry(),
                runtime.boards(),
                runtime.agent_sessions(),
                runtime.worktrees(),
                runtime.agent_run_executor(),
            );
            let agents: Vec<WorkingAgentDto> = handler
                .handle()
                .await
                .map_or_else(|_| Vec::new(), |own| own.into_iter().map(Into::into).collect());
            let data = serde_json::to_string(&agents).unwrap_or_else(|_| "[]".to_owned());
            if data != last {
                last.clone_from(&data);
                let event = Event::default().event("activity").data(data);
                if tx.send(Ok(event)).await.is_err() {
                    break;
                }
            }
            tokio::time::sleep(LOOK_EVERY).await;
        }
    });
    Sse::new(ReceiverStream::new(rx))
        .keep_alive(KeepAlive::new().interval(Duration::from_secs(15)).text("keepalive"))
}
