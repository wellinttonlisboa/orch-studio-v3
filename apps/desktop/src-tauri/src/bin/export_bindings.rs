//! Generates TypeScript IPC bindings.

use orch_contracts::terminal::TerminalOutputEventDto;
use orch_desktop_lib::commands;
use specta_typescript::Typescript;
use tauri_specta::{Builder, collect_commands, collect_events};

fn main() {
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../src/infrastructure/generated/bindings.ts");
    std::fs::create_dir_all(out.parent().expect("parent")).expect("mkdir");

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
            commands::terminal::start_terminal_session,
            commands::terminal::write_terminal_input,
            commands::terminal::resize_terminal,
            commands::terminal::stop_terminal_session,
        ])
        .events(collect_events![TerminalOutputEventDto]);

    builder.export(Typescript::default(), &out).expect("export TypeScript bindings");
}
