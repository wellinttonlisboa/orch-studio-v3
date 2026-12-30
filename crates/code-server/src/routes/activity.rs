//! Agents at work, told as they change.

use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use application::activity::ActivityEvent;
use application::activity::use_cases::{ListActivityAfterHandler, ListActivityAfterQuery};
use application::agent_run::use_cases::ListWorkingAgentsHandler;
use axum::Router;
use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::get;
use bootstrap::Runtime;
use contracts::activity::ActivityEventDto;
use domain::{ActivityEventId, ActivityEventKind};
use serde::Deserialize;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;

use crate::state::AppState;

const HEARTBEAT: Duration = Duration::from_secs(15);
/// Slow readers lose live events and resume from the log.
const LIVE: usize = 16;

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/events/activity", get(sse_activity))
}

#[derive(Deserialize)]
struct ActivityQuery {
    after: Option<u64>,
}

async fn sse_activity(
    State(state): State<AppState>,
    Query(query): Query<ActivityQuery>,
    headers: HeaderMap,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let after = resume_after(query.after, &headers);
    let (tx, rx) = mpsc::channel::<Result<Event, Infallible>>(LIVE);
    let runtime: Arc<Runtime> = Arc::clone(&state.runtime);
    tokio::spawn(async move {
        // Subscribe first so a publish during catch-up is not lost.
        let mut live = runtime.activity_log().subscribe();
        let mut last = after;
        if send_catch_up(&runtime, after, &tx, &mut last).await.is_err() {
            return;
        }
        loop {
            match live.recv().await {
                Ok(event) if event.id.get() > last => {
                    last = event.id.get();
                    if tx.send(Ok(sse_event(&event))).await.is_err() {
                        break;
                    }
                }
                Ok(_) => {}
                Err(RecvError::Lagged(_) | RecvError::Closed) => break,
            }
        }
    });
    Sse::new(ReceiverStream::new(rx))
        .keep_alive(KeepAlive::new().interval(HEARTBEAT).text("keepalive"))
}

fn resume_after(after: Option<u64>, headers: &HeaderMap) -> u64 {
    let header = headers
        .get("last-event-id")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    after.unwrap_or(0).max(header)
}

async fn send_catch_up(
    runtime: &Runtime,
    after: u64,
    tx: &mpsc::Sender<Result<Event, Infallible>>,
    last: &mut u64,
) -> Result<(), ()> {
    let missed = ListActivityAfterHandler::new(runtime.activity_log())
        .handle(ListActivityAfterQuery { after })
        .await
        .unwrap_or_default();
    if missed.is_empty() {
        let snapshot = current_snapshot(runtime).await;
        tx.send(Ok(sse_event(&snapshot))).await.map_err(|_| ())?;
        return Ok(());
    }
    for event in missed {
        *last = event.id.get();
        tx.send(Ok(sse_event(&event))).await.map_err(|_| ())?;
    }
    Ok(())
}

async fn current_snapshot(runtime: &Runtime) -> ActivityEvent {
    let handler = ListWorkingAgentsHandler::new(
        runtime.projects(),
        runtime.agent_run_registry(),
        runtime.boards(),
        runtime.agent_sessions(),
        runtime.worktrees(),
        runtime.agent_run_executor(),
    );
    let working_agents = handler.handle().await.unwrap_or_default();
    ActivityEvent {
        id: ActivityEventId::new(0),
        kind: ActivityEventKind::ActivityChanged,
        at_unix_ms: runtime.clock().unix_millis(),
        working_agents,
    }
}

fn sse_event(event: &ActivityEvent) -> Event {
    let dto = ActivityEventDto::from(event.clone());
    let data = serde_json::to_string(&dto).unwrap_or_else(|_| "{}".to_owned());
    let mut frame = Event::default().event("activity").data(data);
    // A snapshot with id 0 must not rewind Last-Event-ID on the client.
    if dto.event_id > 0 {
        frame = frame.id(dto.event_id.to_string());
    }
    frame
}
