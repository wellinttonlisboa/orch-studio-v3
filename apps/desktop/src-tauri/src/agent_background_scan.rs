//! Periodic and focus-triggered agent re-detection for the desktop shell.

use std::sync::Arc;
use std::time::Duration;

use orch_application::agent::use_cases::list_installed_agents::{
    ListInstalledAgentsHandler, ListInstalledAgentsQuery,
};
use orch_application::agent::use_cases::rescan_installed_agents::{
    RescanInstalledAgentsHandler, RescanInstalledAgentsQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::agent::AgentsChangedEvent;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tokio::sync::Mutex;
use tokio::time::{Instant, interval};

const BACKGROUND_INTERVAL: Duration = Duration::from_secs(60);
const FOCUS_COOLDOWN: Duration = Duration::from_secs(15);

struct FocusGate {
    last_scan: Option<Instant>,
}

/// Starts non-blocking background agent scans and change notifications.
pub fn spawn_agent_background_scan<R: Runtime>(handle: AppHandle<R>, runtime: Arc<OrchRuntime>) {
    let periodic_handle = handle.clone();
    let periodic_runtime = Arc::clone(&runtime);
    tauri::async_runtime::spawn(async move {
        let _ = run_scan_and_notify(&periodic_handle, &periodic_runtime).await;
        let mut ticker = interval(BACKGROUND_INTERVAL);
        ticker.tick().await;
        loop {
            ticker.tick().await;
            let _ = run_scan_and_notify(&periodic_handle, &periodic_runtime).await;
        }
    });

    let focus_gate = Arc::new(Mutex::new(FocusGate { last_scan: None }));
    for (_label, window) in handle.webview_windows() {
        let focus_handle = handle.clone();
        let focus_runtime = Arc::clone(&runtime);
        let gate = Arc::clone(&focus_gate);
        window.on_window_event(move |event| {
            if !matches!(event, tauri::WindowEvent::Focused(true)) {
                return;
            }
            let handle = focus_handle.clone();
            let runtime = Arc::clone(&focus_runtime);
            let gate = Arc::clone(&gate);
            tauri::async_runtime::spawn(async move {
                let mut guard = gate.lock().await;
                if let Some(last) = guard.last_scan
                    && last.elapsed() < FOCUS_COOLDOWN
                {
                    return;
                }
                guard.last_scan = Some(Instant::now());
                drop(guard);
                let _ = run_scan_and_notify(&handle, &runtime).await;
            });
        });
    }
}

async fn run_scan_and_notify<R: Runtime>(
    handle: &AppHandle<R>,
    runtime: &Arc<OrchRuntime>,
) -> Result<(), orch_application::shared::ports::PortError> {
    let store = runtime.agent_store();
    let prior = ListInstalledAgentsHandler::new(store)
        .handle(ListInstalledAgentsQuery)
        .await
        .ok()
        .map(|out| out.snapshot);
    let after =
        RescanInstalledAgentsHandler::new(store).handle(RescanInstalledAgentsQuery).await?.snapshot;
    let should_emit = prior.is_none_or(|p| p.materially_differs_from(&after));
    if should_emit {
        let event = AgentsChangedEvent { detected_at: after.detected_at().to_owned() };
        let _ = handle.emit("agents:changed", event);
    }
    Ok(())
}
