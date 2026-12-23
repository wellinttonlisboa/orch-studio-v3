//! Tauri v2 IPC adapter over application use cases.

#![warn(missing_docs)]

pub mod commands;
mod runtime;

use commands::AppRuntime;
use runtime::init_runtime;
use specta_typescript::Typescript;
use tauri::Manager;
use tauri_specta::{Builder, collect_commands};

/// Starts the Orch Studio desktop shell (Tauri v2).
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let builder = Builder::<tauri::Wry>::new().commands(collect_commands![
        commands::get_system_health,
        commands::detect_installed_agents,
        commands::list_projects,
    ]);

    #[cfg(debug_assertions)]
    builder
        .export(
            Typescript::default(),
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/generated/bindings.ts"),
        )
        .expect("failed to export TypeScript IPC bindings");

    tauri::Builder::default()
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            let handle = app.handle().clone();
            tauri::async_runtime::block_on(async {
                let runtime = init_runtime().await?;
                handle.manage(AppRuntime(runtime));
                Ok::<(), orch_application::ports::PortError>(())
            })
            .map_err(|err: orch_application::ports::PortError| {
                Box::<dyn std::error::Error>::from(std::io::Error::other(err.to_string()))
            })?;
            let _ = builder.mount_events(app);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
