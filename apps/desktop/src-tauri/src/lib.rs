//! Tauri v2 IPC driving adapter.

pub mod commands;

mod agent_background_scan;
pub mod ipc_builder;
mod runtime;
#[cfg(desktop)]
pub(crate) mod updater_plugin;

use std::sync::Arc;

use commands::{AgentRunSubscriptions, AppRuntime};
use ipc_builder::ipc_builder;
use runtime::init_runtime;
#[cfg(debug_assertions)]
use specta_typescript::Typescript;
use tauri::Manager;

/// Starts the Orch Studio desktop shell.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let builder = ipc_builder();

    #[cfg(debug_assertions)]
    builder
        .export(
            Typescript::default(),
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../src/infrastructure/generated/bindings.ts"),
        )
        .expect("failed to export TypeScript IPC bindings");

    let mut tauri_builder = tauri::Builder::default().plugin(tauri_plugin_dialog::init());
    #[cfg(desktop)]
    {
        tauri_builder = tauri_builder.plugin(tauri_plugin_process::init());
        if let Some(plugin) = updater_plugin::try_updater_plugin() {
            tauri_builder = tauri_builder.plugin(plugin);
        }
    }
    tauri_builder
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            let handle = app.handle().clone();
            tauri::async_runtime::block_on(async {
                let runtime = Arc::new(init_runtime().await?);
                agent_background_scan::spawn_agent_background_scan(
                    handle.clone(),
                    Arc::clone(&runtime),
                );
                handle.manage(AppRuntime(runtime));
                handle.manage(AgentRunSubscriptions::new());
                Ok::<(), orch_application::shared::ports::PortError>(())
            })
            .map_err(|err: orch_application::shared::ports::PortError| {
                Box::<dyn std::error::Error>::from(std::io::Error::other(err.to_string()))
            })?;
            let _ = builder.mount_events(app);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
