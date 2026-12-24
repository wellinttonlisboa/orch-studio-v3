//! Background tasks forwarding agent run events to the shell.

use std::collections::HashMap;

use orch_domain::AgentRunEvent;
use tauri::AppHandle;
use tauri_specta::Event;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

use orch_contracts::board::{AgentRunEventDto, AgentRunStreamEventDto};

/// Cancels per-run event forwarders.
pub struct AgentRunSubscriptions {
    tasks: Mutex<HashMap<String, JoinHandle<()>>>,
}

impl AgentRunSubscriptions {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self { tasks: Mutex::new(HashMap::new()) }
    }

    /// Stops any existing forwarder for `run_id`.
    pub async fn stop(&self, run_id: &str) {
        let mut tasks = self.tasks.lock().await;
        if let Some(handle) = tasks.remove(run_id) {
            handle.abort();
        }
    }

    /// Spawns a forwarder for validated subscription `run_id`.
    pub async fn start(
        &self,
        app: AppHandle,
        project_id: String,
        card_id: String,
        run_id: String,
        mut receiver: tokio::sync::broadcast::Receiver<AgentRunEvent>,
    ) {
        self.stop(&run_id).await;
        let run_id_event = run_id.clone();
        let map_key = run_id;
        let handle = tokio::spawn(async move {
            loop {
                match receiver.recv().await {
                    Ok(event) => {
                        let terminal = matches!(
                            event,
                            AgentRunEvent::Completed
                                | AgentRunEvent::Failed { .. }
                                | AgentRunEvent::Stopped
                        );
                        let dto = AgentRunStreamEventDto {
                            project_id: project_id.clone(),
                            card_id: card_id.clone(),
                            run_id: run_id_event.clone(),
                            event: AgentRunEventDto::from(event),
                        };
                        let _ = dto.emit(&app);
                        if terminal {
                            break;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
        });
        self.tasks.lock().await.insert(map_key, handle);
    }
}

impl Default for AgentRunSubscriptions {
    fn default() -> Self {
        Self::new()
    }
}
