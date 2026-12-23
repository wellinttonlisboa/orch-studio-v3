//! Tauri v2 IPC driving adapter.

pub mod commands;

mod runtime;

use std::sync::Arc;

use commands::AppRuntime;
use orch_contracts::terminal::TerminalOutputEventDto;
use runtime::init_runtime;
use specta_typescript::Typescript;
use tauri::Manager;
use tauri_specta::{Builder, collect_commands, collect_events};

/// Starts the Orch Studio desktop shell.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let builder = Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            commands::health::get_system_health,
            commands::agents::detect_installed_agents,
            commands::projects::list_projects,
            commands::projects::register_project,
            commands::projects::remove_project,
            commands::projects::pick_project_directory,
            commands::doctor::run_doctor,
            commands::doctor::run_project_doctor,
            commands::project_init::analyze_project,
            commands::project_init::initialize_project,
            commands::git::get_project_git_status,
            commands::git::stage_files,
            commands::git::unstage_files,
            commands::git::commit_changes,
            commands::board::get_board,
            commands::board::create_card,
            commands::board::update_card,
            commands::board::move_card,
            commands::board::delete_card,
            commands::sprints::list_project_sprints,
            commands::sprints::create_project_sprint,
            commands::sprints::get_project_sprint,
            commands::sprints::update_project_sprint,
            commands::sprints::delete_project_sprint,
            commands::sprints::project_sprint_report,
            commands::knowledge::list_adrs,
            commands::knowledge::create_adr,
            commands::knowledge::get_adr,
            commands::knowledge::update_adr,
            commands::knowledge::delete_adr,
            commands::knowledge::list_rules,
            commands::knowledge::create_rule,
            commands::knowledge::list_memories,
            commands::knowledge::create_memory,
            commands::terminal::start_terminal_session,
            commands::terminal::write_terminal_input,
            commands::terminal::resize_terminal,
            commands::terminal::stop_terminal_session,
        ])
        .events(collect_events![TerminalOutputEventDto]);

    #[cfg(debug_assertions)]
    builder
        .export(
            Typescript::default(),
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../src/infrastructure/generated/bindings.ts"),
        )
        .expect("failed to export TypeScript IPC bindings");

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            let handle = app.handle().clone();
            tauri::async_runtime::block_on(async {
                let runtime = Arc::new(init_runtime().await?);
                handle.manage(AppRuntime(runtime));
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
